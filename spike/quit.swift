import AppKit
print(NSRunningApplication(processIdentifier: Int32(CommandLine.arguments[1])!)?.terminate() ?? false)
