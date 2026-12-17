\name{linear_recurrence_nth_mod}
\alias{linear_recurrence_nth_mod}
\title{The n-th term of a linear recurrence modulo a number}
\usage{
linear_recurrence_nth_mod(coeffs, init, n, p)
}
\arguments{
\item{coeffs}{Coefficients, each below \code{p}.}
\item{init}{The first terms, as many as \code{coeffs}.}
\item{n}{Index, from 0.}
\item{p}{The modulus, 2 or more.}
}
\value{The term, as a decimal string.}
\description{The n-th term of a linear recurrence modulo a number.}
