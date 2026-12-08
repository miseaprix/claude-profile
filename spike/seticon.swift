// usage: seticon <source.icns> <app>  — teinte en violet et pose l'icône Finder
import AppKit
import CoreImage
let a = CommandLine.arguments
let img = NSImage(contentsOfFile: a[1])!
img.size = NSSize(width: 1024, height: 1024)
let ci = CIImage(data: img.tiffRepresentation!)!
let f = CIFilter(name: "CIHueAdjust")!
f.setValue(ci, forKey: kCIInputImageKey); f.setValue(-1.95, forKey: kCIInputAngleKey)
let rep = NSCIImageRep(ciImage: f.outputImage!)
let out = NSImage(size: NSSize(width: 512, height: 512))
out.lockFocus(); rep.draw(in: NSRect(x: 0, y: 0, width: 512, height: 512)); out.unlockFocus()
try! NSBitmapImageRep(data: out.tiffRepresentation!)!.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: a[3]))
print("setIcon:", NSWorkspace.shared.setIcon(out, forFile: a[2], options: []))
