import RiceMathSequences

do {
    print("Ways to pick 5 of 12: \(try binomial(12, 5))")
    print("The 50th Fibonacci number: \(try fibonacci(50))")
    print("Is 1000003 prime? \(try isPrime(1_000_003))")
    print("First primes: \(try primesInto(count: 8))")
    print("Binomial transform: \(try binomialTransform([1, 1, 1, 1]))")
    print("Quality of the triple 1, 8, 9: \(try abcQuality(1, 8, 9))")
    _ = try factorial(40)
} catch let error as SequencesError {
    print("Error kind: \(error.kind)")
    print("Argument: \(error.field.isEmpty ? "none" : error.field)")
    print("Message: \(error)")
}
