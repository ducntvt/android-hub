import importlib.util
import os
from pathlib import Path
import subprocess
import tempfile
import unittest

spec = importlib.util.spec_from_file_location('qa_package', Path(__file__).with_name('build-android-hub-qa.py'))
qa = importlib.util.module_from_spec(spec)
spec.loader.exec_module(qa)


class LauncherTests(unittest.TestCase):
    def test_p2_has_one_persistent_root_and_all_rendering_features(self):
        with tempfile.TemporaryDirectory(prefix='hub p2 ') as directory:
            root = Path(directory).resolve()
            binary = root / 'android-hub'
            binary.write_text("""#!/bin/sh
echo "$ANDROID_HUB_ROOT"
echo "$ANDROID_HUB_ADAPTIVE_RENDERING $ANDROID_HUB_SUSPEND_STREAM $ANDROID_HUB_COALESCE_DRAG $ANDROID_HUB_DIRECT_TEXTURE"
echo "$ICED_PRESENT_MODE $ANDROID_HUB_MMAP"
""")
            binary.chmod(0o755)
            launcher = root / 'qa'
            launcher.write_text(qa.render_launcher(p2=True, present_mode='vsync'))
            result = subprocess.check_output(
                ['/bin/sh', launcher], text=True, env={'HOME': directory, 'ICED_PRESENT_MODE': 'no_vsync'})
            self.assertEqual(result.splitlines(), [
                f'{directory}/Library/Application Support/Android Hub QA P2', '1 1 1 1', 'vsync 1'])
            self.assertNotIn('ANDROID_HUB_DIRECT_TEXTURE', qa.render_launcher())

    def test_develop_uses_all_optimizations_with_its_own_data(self):
        launcher = qa.render_launcher(develop=True)
        self.assertIn('Application Support/Android Hub Develop"', launcher)
        self.assertNotIn('QA P2', launcher)
        self.assertNotIn('qa_root', launcher)
        self.assertEqual(launcher, qa.render_launcher(p2=True).replace('Android Hub QA P2', 'Android Hub Develop'))
        with self.assertRaises(ValueError):
            qa.render_launcher(p2=True, develop=True)

    def test_presentation_override_is_optional_and_scoped_to_the_launcher(self):
        for mode in ('vsync', 'no_vsync'):
            launcher = qa.render_launcher('1000x640', present_mode=mode)
            self.assertIn('export ANDROID_HUB_WINDOW_SIZE=1000x640\n', launcher)
            self.assertIn(f'export ICED_PRESENT_MODE={mode}\nexec ', launcher)
        self.assertNotIn('ICED_PRESENT_MODE', qa.render_launcher())
        for value in ('', 'fifo', 'vsync\nid', '$(id)', 'no_vsync; exit'):
            with self.assertRaises(ValueError):
                qa.render_launcher(present_mode=value)

    def test_window_size_is_bounded_and_never_shell_text(self):
        self.assertIn('export ANDROID_HUB_WINDOW_SIZE=1000x640\n', qa.render_launcher('1000x640'))
        self.assertEqual(qa.render_launcher(), qa.LAUNCHER)
        for value in ['999x640', '1000x639', '1000x640;touch /tmp/x', '$(id)', '1000x99999']:
            with self.assertRaises(ValueError):
                qa.render_launcher(value)

    def test_spaces_isolation_and_arguments(self):
        # Exercise only a shell fixture, never the GUI or actual guest data.
        with tempfile.TemporaryDirectory(prefix='hub qa ') as directory:
            root = Path(directory).resolve()
            binary_dir = root / 'Android Hub QA.app/Contents/MacOS'
            binary_dir.mkdir(parents=True)
            launcher = binary_dir / 'qa'
            launcher.write_text(qa.LAUNCHER)
            binary = binary_dir / 'android-hub'
            binary.write_text('#!/bin/sh\nprintf "%s\\n" "$ANDROID_HUB_ROOT" "${ANDROID_SDK_ROOT-unset}" "${P0_JAVA_HOME-unset}" "${ANDROID_HUB_JAVA_HOME-unset}" "$@"\n')
            binary.chmod(0o755)
            env = dict(os.environ, ANDROID_HUB_ROOT='/wrong', ANDROID_SDK_ROOT='/wrong', P0_JAVA_HOME='/wrong', ANDROID_HUB_JAVA_HOME='/wrong')
            result = subprocess.run(['/bin/sh', str(launcher), 'one argument'], env=env, capture_output=True, text=True, check=True)
            self.assertEqual(result.stdout.splitlines(), [str(root / 'data'), 'unset', 'unset', 'unset', 'one argument'])

    def test_existing_destination_is_never_replaced(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / 'binary'
            source.write_text('fixture')
            with self.assertRaises(FileExistsError):
                qa.package(root, source)
            self.assertEqual(source.read_text(), 'fixture')
