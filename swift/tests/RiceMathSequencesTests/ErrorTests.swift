import RiceMathSequences
import XCTest

final class ErrorTests: XCTestCase {
    func testInvalidInputNamesTheArgument() {
        XCTAssertThrowsError(try totient(0)) { error in
            guard let e = error as? SequencesError else { return XCTFail("wrong error type") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "n")
            XCTAssertEqual(e.position, 1)
        }
    }

    func testOverflowKind() {
        XCTAssertThrowsError(try factorial(40)) { error in
            XCTAssertEqual((error as? SequencesError)?.kind, .overflow)
            XCTAssertTrue("\(error)".hasPrefix("OVERFLOW"), "\(error)")
        }
    }

    func testNegativeLengthIsInvalidInput() {
        XCTAssertThrowsError(try primesInto(count: -1)) { error in
            XCTAssertEqual((error as? SequencesError)?.kind, .invalidInput)
        }
    }

    func testShortBufferIsAnError() {
        XCTAssertThrowsError(try eulerTransform([1, 2, 3], outLen: 1)) { error in
            XCTAssertEqual((error as? SequencesError)?.kind, .invalidInput)
        }
    }

    func testEveryKindHasAName() {
        for kind in ErrorKind.allCases { XCTAssertFalse(kind.libraryName.isEmpty) }
    }

    func testResultsAreSendable() {
        func needsSendable<T: Sendable>(_: T.Type) {}
        needsSendable(SequencesError.self)
        needsSendable(Fraction.self)
        needsSendable(PrimeFactor.self)
        needsSendable(ErrorKind.self)
    }
}
