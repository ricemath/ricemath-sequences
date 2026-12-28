import Foundation
import XCTest

/// The root of the repository, found from the path of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Reads a text file of the repository; a missing file is a failure.
func readRepositoryFile(_ path: String, file: StaticString = #filePath, line: UInt = #line) -> String {
    let url = repositoryRoot.appendingPathComponent(path)
    guard let text = try? String(contentsOf: url, encoding: .utf8) else {
        XCTFail("cannot read \(url.path)", file: file, line: line)
        return ""
    }
    return text
}
