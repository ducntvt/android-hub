"""Collect the MIR from the same build as the library's standard dependencies."""

load("@rattle//bazel:rules.bzl", "CrateInfo")

def _export(ctx):
    files = []
    for mir in ctx.attr.crate[CrateInfo].mir.to_list():
        if mir.basename in ["hub_records.rtm", "std.rtm", "alloc.rtm"]:
            output = ctx.actions.declare_file("inputs/" + mir.basename)
            ctx.actions.symlink(output = output, target_file = mir)
            files.append(output)
    if len(files) != 3:
        fail("Missing records or standard library MIR")
    return [DefaultInfo(files = depset(files))]

records_mir = rule(
    implementation = _export,
    attrs = {"crate": attr.label(providers = [CrateInfo])},
)
