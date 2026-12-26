\name{lagrange_points}
\alias{lagrange_points}
\alias{lagrange_points_f32}
\title{Finds the five Lagrange points of two large bodies}
\description{Finds the five Lagrange points of two large bodies. Use it to see where a small body can rest in the rotating frame.

The function \code{lagrange_points_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
lagrange_points(m)
lagrange_points_f32(m)
}
\arguments{
\item{m}{mass ratio; finite, greater than zero and at most 1/2.}
}
\value{The five points \code{l1} to \code{l5}, each as \code{[x, y, z]} in distance units.}
\section{Errors}{It fails when: \code{m} breaks the limits above, or the search does not converge in 200 steps. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
