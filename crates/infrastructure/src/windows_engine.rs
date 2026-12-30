//! The helper joins a per-profile job before spawning the emulator. Only
//! descendants of that launch can appear in the corresponding Hub session.
use super::{Backend, Profile, err};
use android_hub_domain::Runtime;
use std::{
    collections::BTreeMap,
    fs::OpenOptions,
    io,
    os::windows::{
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
        process::CommandExt,
    },
    process::{Child, Command, Stdio},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{JobObjects::*, ProcessStatus::*, Threading::*},
};

fn handle(raw: HANDLE) -> io::Result<OwnedHandle> {
    if raw.is_null() {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: called only with newly created, non-null kernel handles.
    Ok(unsafe { OwnedHandle::from_raw_handle(raw) })
}
fn job_name(b: &Backend, p: &Profile) -> Result<Vec<u16>, String> {
    let root = b.root.canonicalize().map_err(err)?;
    let key = crate::images::digest(root.as_os_str().as_encoded_bytes());
    Ok(format!("Local\\AndroidHub-{key}-{}-{}", p.id, p.port)
        .encode_utf16()
        .chain([0])
        .collect())
}

#[repr(C)]
#[derive(Default)]
struct Members {
    assigned: u32,
    count: u32,
    ids: [usize; 32],
}

impl Backend {
    pub(super) fn engines(
        &self,
        profiles: &[Profile],
    ) -> Result<BTreeMap<String, Runtime>, String> {
        let mut map = BTreeMap::new();
        for p in profiles {
            let name = job_name(self, p)?;
            // SAFETY: NUL-terminated name; JOB_OBJECT_QUERY only.
            let job = match handle(unsafe { OpenJobObjectW(4, 0, name.as_ptr()) }) {
                Ok(j) => j,
                Err(e) if e.raw_os_error() == Some(ERROR_FILE_NOT_FOUND as i32) => continue,
                Err(e) => return Err(err(e)),
            };
            let mut members = Members::default();
            // SAFETY: repr(C) matches JOBOBJECT_BASIC_PROCESS_ID_LIST, with room for 32 IDs.
            if unsafe {
                QueryInformationJobObject(
                    job.as_raw_handle(),
                    JobObjectBasicProcessIdList,
                    (&raw mut members).cast(),
                    size_of::<Members>() as u32,
                    std::ptr::null_mut(),
                )
            } == 0
            {
                return Err(err(io::Error::last_os_error()));
            }
            for &id in members
                .ids
                .get(..members.count as usize)
                .ok_or("Too many engine processes")?
            {
                let pid = id as u32;
                // SAFETY: no borrowed pointer escapes. Revalidate membership after opening the PID.
                let proc = match handle(unsafe { OpenProcess(PROCESS_QUERY_INFORMATION, 0, pid) }) {
                    Ok(h) => h,
                    Err(e) if e.raw_os_error() == Some(ERROR_INVALID_PARAMETER as i32) => {
                        continue;
                    }
                    Err(e) => return Err(err(e)),
                };
                let mut member = 0;
                let mut buf = [0u16; 32768];
                let mut n = buf.len() as u32;
                let mut stats = PROCESS_MEMORY_COUNTERS::default();
                // SAFETY: handles are owned for all queries and buffers have the advertised lengths.
                unsafe {
                    if IsProcessInJob(proc.as_raw_handle(), job.as_raw_handle(), &mut member) == 0 {
                        return Err(format!(
                            "Cannot check job membership for {pid}: {}",
                            io::Error::last_os_error()
                        ));
                    }
                    if member == 0 {
                        return Err(format!("Process {pid} left Hub job"));
                    }
                    if QueryFullProcessImageNameW(proc.as_raw_handle(), 0, buf.as_mut_ptr(), &mut n)
                        == 0
                    {
                        return Err(format!(
                            "Cannot identify process {pid}: {}",
                            io::Error::last_os_error()
                        ));
                    }
                    let exe = String::from_utf16_lossy(&buf[..n as usize]).to_ascii_lowercase();
                    if !exe.ends_with(r"\qemu-system-x86_64.exe")
                        && !exe.ends_with(r"\qemu-system-x86_64-headless.exe")
                    {
                        continue;
                    }
                    let memory = (K32GetProcessMemoryInfo(
                        proc.as_raw_handle(),
                        &mut stats,
                        size_of::<PROCESS_MEMORY_COUNTERS>() as u32,
                    ) != 0)
                        .then_some(stats.WorkingSetSize as u64 / 1024);
                    if map
                        .insert(
                            p.id.clone(),
                            Runtime {
                                pid: Some(pid),
                                cpu_percent: None,
                                rss_kib: memory,
                            },
                        )
                        .is_some()
                    {
                        return Err("Duplicate QEMU session".into());
                    }
                }
            }
        }
        Ok(map)
    }
    pub(super) fn launch_windows(&self, p: &Profile) -> Result<Child, String> {
        let log = OpenOptions::new()
            .append(true)
            .create(true)
            .open(self.runtime().join(format!("{}.log", p.id)))
            .map_err(err)?;
        Command::new(std::env::current_exe().map_err(err)?)
            .arg("--windows-engine")
            .arg(&p.id)
            .env("ANDROID_HUB_ROOT", &self.root)
            .env("ANDROID_SDK_ROOT", &self.sdk)
            .stdin(Stdio::null())
            .stdout(log.try_clone().map_err(err)?)
            .stderr(log)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()
            .map_err(err)
    }
}
pub fn run_windows_engine() -> Result<(), String> {
    let root = std::env::var_os("ANDROID_HUB_ROOT").ok_or("Missing root")?;
    let b = Backend::new(root.into())?;
    let p = b.existing(&std::env::args().nth(2).ok_or("Missing profile")?)?;
    p.validate()?;
    let name = job_name(&b, &p)?;
    // SAFETY: default ACL, NUL-terminated job name, current process pseudo-handle.
    let job = unsafe {
        let raw = CreateJobObjectW(std::ptr::null(), name.as_ptr());
        let existing = GetLastError() == ERROR_ALREADY_EXISTS;
        let job = handle(raw).map_err(err)?;
        if existing {
            return Err("Engine job already exists".into());
        }
        if AssignProcessToJobObject(job.as_raw_handle(), GetCurrentProcess()) == 0 {
            return Err(err(io::Error::last_os_error()));
        }
        job
    };
    let status = Command::new(b.sdk.join("emulator/emulator.exe"))
        .env("ANDROID_HOME", &b.sdk)
        .env("ANDROID_AVD_HOME", b.avds())
        .env("ANDROID_USER_HOME", b.runtime().join("emulator-user"))
        .args([
            "-avd",
            &p.id,
            "-port",
            &p.port.to_string(),
            "-memory",
            &p.ram_mb.to_string(),
            "-cores",
            &p.cpus.to_string(),
            "-skin",
            &format!("{}x{}", p.width, p.height),
            "-gpu",
            "auto",
            "-no-window",
            "-grpc-use-token",
            "-grpc",
            &(p.port + 3000).to_string(),
            "-no-snapshot",
            "-no-boot-anim",
            "-vsync-rate",
            &p.fps.to_string(),
            "-camera-back",
            "none",
            "-camera-front",
            "none",
        ])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_err(err)?;
    drop(job);
    if status.success() {
        Ok(())
    } else {
        Err(format!("Emulator exited {status}"))
    }
}
