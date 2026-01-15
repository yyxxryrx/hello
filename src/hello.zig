const std = @import("std");

export fn hello_zig() void {
    std.fs.File.stdout().writeAll("Hello, Zig!\n") catch {};
}
