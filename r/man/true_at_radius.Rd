\name{true_at_radius}
\alias{true_at_radius}
\alias{true_at_radius_f32}
\title{Finds a direction on a path that reaches a chosen distance}
\description{Finds a direction on a path that reaches a chosen distance. Use it to locate an outward crossing of that distance.

The function \code{true_at_radius_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
true_at_radius(p, e, r)
true_at_radius_f32(p, e, r)
}
\arguments{
\item{p}{semi-latus rectum in \code{L}; finite and greater than zero.}
\item{e}{dimensionless eccentricity; finite and at least zero.}
\item{r}{required radius in \code{L}; finite and greater than zero.}
}
\value{Nonnegative true anomaly in \code{[0, pi]} rad; the negative angle gives the other crossing.}
\section{Errors}{It fails when: An input breaks the limits above, the path is a circle, the radius is unreachable, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
