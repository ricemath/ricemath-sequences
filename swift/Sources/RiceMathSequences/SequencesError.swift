import CRiceMathSequences

/// The kind of an error that the C library reports.
public enum ErrorKind: Int32, Sendable, CaseIterable {
    case invalidInput = 1
    case overflow = 2
    case noValue = 3
    case nullPointer = 4
    case panic = 5
    case unknownError = 6

    /// The name that the C library gives to this kind.
    public var libraryName: String {
        String(cString: rm_sequences_error_kind_name(rawValue))
    }
}

/// An error from a call of the library.
public struct SequencesError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The one-based position of the argument at fault, or 0 when none is named.
    public let position: Int
    /// The name of the argument at fault, or an empty text.
    public let field: String
    /// The reason in words.
    public let reason: String

    init(code: Int32, detail: RmSequencesErrorDetail) {
        let raw = rm_sequences_error_kind(code)
        kind = ErrorKind(rawValue: raw) ?? .unknownError
        position = Int(code >> 8)
        var f = detail.field
        var r = detail.reason
        field = withUnsafeBytes(of: &f) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
        reason = withUnsafeBytes(of: &r) { String(decoding: $0.prefix { $0 != 0 }, as: UTF8.self) }
    }

    /// A text with the kind, the argument and the reason.
    public var description: String {
        var text = kind.libraryName
        if !field.isEmpty { text += " (argument \(field))" }
        if !reason.isEmpty { text += ": \(reason)" }
        return text
    }
}
