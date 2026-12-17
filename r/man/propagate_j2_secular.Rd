\name{propagate_j2_secular}
\alias{propagate_j2_secular}
\alias{propagate_j2_secular_f32}
\title{Estimates the later average path when the central body has a bulge}
\description{Estimates the later average path when the central body has a bulge. Use it for slow changes over many orbits.

The function \code{propagate_j2_secular_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
propagate_j2_secular(elements, dt, mu, j2, r_eq)
propagate_j2_secular_f32(elements, dt, mu, j2, r_eq)
}
\arguments{
\item{elements}{elliptic classical input, with the fields and limits above.}
\item{dt}{time step in \code{t}; finite, with either sign or zero.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
\item{j2}{dimensionless bulge coefficient; any finite value.}
\item{r_eq}{central body equatorial radius in \code{L}; finite and greater than zero.}
}
\value{Classical mean elements; \code{p}, \code{e}, and \code{i} stay fixed; \code{raan} and \code{argp} are in \code{[0, 2 pi)}, and \code{nu} is in \code{(-pi, pi]} rad.}
\section{Errors}{It fails when: An input breaks the limits above, a calculated value is not finite, or the equation search cannot finish within its limits. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
