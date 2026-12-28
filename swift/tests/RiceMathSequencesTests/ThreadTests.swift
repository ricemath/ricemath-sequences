import Foundation
import RiceMathSequences
import XCTest

final class ThreadTests: XCTestCase {
    static func sample(_ i: Int) throws -> String {
        let primes = try primesInto(count: 20)
        let t = try binomialTransform([1, 2, Int128(i)])
        return "\(try binomial(40, UInt64(i % 20))) \(try fibonacci(UInt32(i % 90))) \(primes) "
            + "\(try isPrime(1_000_003 + UInt64(i))) \(t)"
    }

    func testFourThreadsAgreeWithOneThread() throws {
        let rounds = 300
        let want = try (0..<rounds).map { try Self.sample($0) }
        let bad = ManyCounter()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for i in 0..<rounds where (try? Self.sample(i)) != want[i] { bad.add() }
        }
        XCTAssertEqual(bad.value, 0)
    }
}

final class ManyCounter: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    func add() { lock.lock(); count += 1; lock.unlock() }
    var value: Int { lock.lock(); defer { lock.unlock() }; return count }
}
