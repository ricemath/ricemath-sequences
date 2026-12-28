import Foundation
import RiceMathSequences
import XCTest

/// Replays the table of exact results that the Java tests replay (tests/fixtures/values.tsv).
/// Every result is an exact integer, so the tolerance is zero. The table has no `Float` data.
final class ReplayTests: XCTestCase {
    struct Skip: Error {}

    static func splitArgs(_ s: String) -> [String] {
        var parts: [String] = []
        var depth = 0
        var current = ""
        for ch in s {
            if ch == "[" { depth += 1 } else if ch == "]" { depth -= 1 }
            if ch == ";" && depth == 0 {
                parts.append(current)
                current = ""
            } else {
                current.append(ch)
            }
        }
        parts.append(current)
        return parts
    }

    static func list<T: FixedWidthInteger>(_ s: String) throws -> [T] {
        let body = s.dropFirst().dropLast()
        if body.isEmpty { return [] }
        return try body.split(separator: ",").map {
            guard let v = T(String($0)) else { throw Skip() }
            return v
        }
    }

    static func num<T: FixedWidthInteger>(_ s: String) throws -> T {
        guard let v = T(s) else { throw Skip() }
        return v
    }

    static func bufLen(_ s: String) throws -> Int {
        guard let v = Int(s), v <= Int(Int32.max) else { throw Skip() }
        return v
    }

    static func text<T>(_ v: [T]) -> String { "[" + v.map { "\($0)" }.joined(separator: ",") + "]" }

    /// The text of the result, in the notation of the table; nil when the package has no such function.
    static func run(_ fn: String, _ a: [String]) throws -> String? {
        switch fn {
        case "totient": return "\(try totient(num(a[0])))"
        case "mobius": return "\(try mobius(num(a[0])))"
        case "divisor_count": return "\(try divisorCount(num(a[0])))"
        case "divisor_sigma": return "\(try divisorSigma(num(a[0]), num(a[1])))"
        case "omega": return "\(try omega(num(a[0])))"
        case "big_omega": return "\(try bigOmega(num(a[0])))"
        case "binomial": return "\(try binomial(num(a[0]), num(a[1])))"
        case "catalan": return "\(try catalan(num(a[0])))"
        case "bell": return "\(try bell(num(a[0])))"
        case "stirling2": return "\(try stirling2(num(a[0]), num(a[1])))"
        case "stirling1": return "\(try stirling1(num(a[0]), num(a[1])))"
        case "factorial": return "\(try factorial(num(a[0])))"
        case "double_factorial": return "\(try doubleFactorial(num(a[0])))"
        case "subfactorial": return "\(try subfactorial(num(a[0])))"
        case "polygonal": return "\(try polygonal(num(a[0]), num(a[1])))"
        case "pyramidal": return "\(try pyramidal(num(a[0]), num(a[1])))"
        case "polygonal_index":
            return try polygonalIndex(num(a[0]), num(a[1])).map { "\($0)" } ?? "none"
        case "fibonacci": return "\(try fibonacci(num(a[0])))"
        case "lucas": return "\(try lucas(num(a[0])))"
        case "fibonacci_into": return text(try fibonacciInto(count: bufLen(a[0])))
        case "partitions_into": return text(try partitionsInto(count: bufLen(a[0])))
        case "distinct_partitions_into": return text(try distinctPartitionsInto(count: bufLen(a[0])))
        case "primes_into": return text(try primesInto(count: bufLen(a[0])))
        case "is_prime": return "\(try isPrime(num(a[0])))"
        case "next_prime": return "\(try nextPrime(num(a[0])))"
        case "prev_prime": return "\(try prevPrime(num(a[0])))"
        case "nth_prime": return "\(try nthPrime(num(a[0])))"
        case "binomial_transform": return text(try binomialTransform(list(a[0]), outLen: bufLen(a[1])))
        case "inverse_binomial_transform":
            return text(try inverseBinomialTransform(list(a[0]), outLen: bufLen(a[1])))
        case "mobius_transform": return text(try mobiusTransform(list(a[0]), outLen: bufLen(a[1])))
        case "inverse_mobius_transform":
            return text(try inverseMobiusTransform(list(a[0]), outLen: bufLen(a[1])))
        case "euler_transform":
            return text(try eulerTransform(list(a[0]), outLen: bufLen(a[1]), workLen: bufLen(a[2])))
        case "inverse_euler_transform":
            return text(try inverseEulerTransform(list(a[0]), outLen: bufLen(a[1]), workLen: bufLen(a[2])))
        case "berlekamp_massey":
            let r = try berlekampMassey(list(a[0]), p: num(a[1]), outLen: bufLen(a[2]), workLen: bufLen(a[3]))
            return "\(r.count);\(text(r))"
        case "guess_linear_recurrence":
            guard let r = try guessLinearRecurrence(list(a[0]), outLen: bufLen(a[1]), workLen: bufLen(a[2]))
            else { return "none" }
            return "\(r.count);\(text(r))"
        case "linear_recurrence_nth":
            return "\(try linearRecurrenceNth(coeffs: list(a[0]), initial: list(a[1]), n: num(a[2]), workLen: bufLen(a[3])))"
        case "linear_recurrence_nth_mod":
            return "\(try linearRecurrenceNthMod(coeffs: list(a[0]), initial: list(a[1]), n: num(a[2]), p: num(a[3]), workLen: bufLen(a[4])))"
        default: return nil
        }
    }

    static let u64Max = "18446744073709551615"

    /// A 64-bit function gives Overflow when the exact value is above the largest 64-bit number.
    static func beyondU64(_ fn: String, _ want: String) -> Bool {
        if fn.hasSuffix("transform") || fn == "guess_linear_recurrence" || fn == "linear_recurrence_nth" {
            return false
        }
        for number in want.split(whereSeparator: { !$0.isNumber }) {
            if number.count > u64Max.count || (number.count == u64Max.count && String(number) > u64Max) {
                return true
            }
        }
        return false
    }

    func testReplayOfTheSharedTable() throws {
        let table = readRepositoryFile("tests/fixtures/values.tsv")
        var rows = 0
        var skipped = 0
        var seen = Set<String>()
        var noWrapper = Set<String>()
        for (index, line) in table.split(separator: "\n", omittingEmptySubsequences: true).enumerated() {
            if line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
            let c = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            XCTAssertGreaterThanOrEqual(c.count, 4, "row \(index + 1)")
            let (fn, args, error, want) = (c[0], Self.splitArgs(c[1]), c[2], c[3])
            let what = "row \(index + 1) \(fn)(\(c[1]))"
            let got: String?
            do {
                got = try Self.run(fn, args)
            } catch is Skip {
                skipped += 1
                continue
            } catch let e as SequencesError {
                rows += 1
                seen.insert(fn)
                if error == "-" && e.kind == .overflow && Self.beyondU64(fn, want) { continue }
                switch error {
                case "Overflow": XCTAssertEqual(e.kind, .overflow, what)
                case "NoValue": XCTAssertEqual(e.kind, .noValue, what)
                default:
                    if error.hasPrefix("InvalidInput:") {
                        XCTAssertEqual(e.kind, .invalidInput, what)
                        XCTAssertEqual(e.field, String(error.dropFirst("InvalidInput:".count)), what)
                    } else {
                        XCTFail("\(what): unexpected \(e)")
                    }
                }
                continue
            }
            guard let value = got else {
                noWrapper.insert(fn)
                continue
            }
            rows += 1
            seen.insert(fn)
            if error != "-" {
                XCTFail("\(what): want error \(error), got \(value)")
            } else {
                XCTAssertEqual(value, want, what)
            }
        }
        XCTAssertGreaterThan(rows, 1500, "too few replayed rows")
        for fn in noWrapper.sorted() {
            print("replay: no result compared for \(fn): the package has no such function (see not-in-this-package.tsv)")
        }
        print("replay: \(rows) rows compared exactly, \(skipped) beyond the Swift argument types")
        print("replay: no Float data in the table; the Float form of abcQuality has no replay data")
    }

    func testFloatFormAgreesWithDoubleForm() throws {
        let d = try abcQuality(1, 8, 9)
        let f = try abcQuality(1, 8, 9, as: Float.self)
        XCTAssertEqual(Double(f), d, accuracy: 1e-6)
        XCTAssertGreaterThan(d, 1.0)
    }
}
