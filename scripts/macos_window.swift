import CoreGraphics
import Foundation

let owner = CommandLine.arguments.count > 1 ? CommandLine.arguments[1] : "AppBrowser"
let title = CommandLine.arguments.count > 2 ? CommandLine.arguments[2] : ""
let windows = (CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]]) ?? []
for window in windows {
    let itemOwner = window[kCGWindowOwnerName as String] as? String ?? ""
    let itemTitle = window[kCGWindowName as String] as? String ?? ""
    guard itemOwner == owner, itemTitle.contains(title), let id = window[kCGWindowNumber as String] as? Int else { continue }
    print("\(id)\t\(itemTitle)")
}
