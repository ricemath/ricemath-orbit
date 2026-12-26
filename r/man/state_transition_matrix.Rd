\name{state_transition_matrix}
\alias{state_transition_matrix}
\alias{state_transition_matrix_f32}
\title{Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later}
\description{Gives the matrix that shows how a small change of the start state of a two-body orbit changes the state later. Use it to carry an error margin or a filter forward.

The function \code{state_transition_matrix_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
state_transition_matrix(state, dt, mu)
state_transition_matrix_f32(state, dt, mu)
}
\arguments{
\item{state}{position in \code{L} and velocity in \code{L/t}; finite, position not zero.}
\item{dt}{time step in \code{t}; finite, may be negative.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{A 6 by 6 matrix of numbers, row by row.}
\section{Errors}{It fails when: An input breaks the limits above, or the propagation or an entry is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
