import Foundation
import XCTest

final class CoverageTests: XCTestCase {
    /// The function names that the C headers declare, read when the test runs.
    static func headerFunctions() -> [String] {
        let text = readRepositoryFile("capi/include/ricemath_sequences.h")
        let pattern = try! NSRegularExpression(pattern: #"\b(rm_sequences_[a-z0-9_]+)\("#)
        var names: [String] = []
        let range = NSRange(text.startIndex..., in: text)
        for m in pattern.matches(in: text, range: range) {
            let name = String(text[Range(m.range(at: 1), in: text)!])
            if !names.contains(name) { names.append(name) }
        }
        return names
    }

    /// The names with a reason in `not-in-this-package.tsv`.
    static func excluded() -> [String: String] {
        var map: [String: String] = [:]
        for line in readRepositoryFile("swift/not-in-this-package.tsv").split(separator: "\n") {
            if line.hasPrefix("#") { continue }
            let cols = line.split(separator: "\t", maxSplits: 1).map(String.init)
            if cols.count == 2, !cols[1].isEmpty { map[cols[0]] = cols[1] }
        }
        return map
    }

    func testEveryHeaderFunctionHasACallOrAReason() {
        let names = Self.headerFunctions()
        XCTAssertFalse(names.isEmpty, "no function found in the C headers")
        var sources = ""
        let dir = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathSequences")
        let files = (try? FileManager.default.contentsOfDirectory(atPath: dir.path)) ?? []
        XCTAssertFalse(files.isEmpty, "no wrapper source found")
        for f in files.sorted() where f.hasSuffix(".swift") {
            sources += readRepositoryFile("swift/Sources/RiceMathSequences/" + f)
        }
        let excluded = Self.excluded()
        var missing: [String] = []
        for name in names where !sources.contains(name + "(") && excluded[name] == nil {
            missing.append(name)
        }
        XCTAssertEqual(missing, [], "functions with no Swift call and no line in not-in-this-package.tsv")
        for name in excluded.keys where !names.contains(name) {
            XCTFail("not-in-this-package.tsv names \(name), which no header declares")
        }
        for name in excluded.keys where sources.contains(name + "(") {
            XCTFail("\(name) has a Swift call and a line in not-in-this-package.tsv")
        }
        print("coverage: \(names.count - excluded.count) functions called, \(excluded.count) with a reason")
    }
}
