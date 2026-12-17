\name{berlekamp_massey}
\alias{berlekamp_massey}
\title{Shortest recurrence modulo a prime}
\usage{
berlekamp_massey(seq, p)
}
\arguments{
\item{seq}{Terms, each below \code{p}.}
\item{p}{A prime.}
}
\value{The coefficients as a character vector (empty when the rule has length 0).}
\description{Shortest recurrence modulo a prime.}
