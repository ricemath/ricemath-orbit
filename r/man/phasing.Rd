\name{phasing}
\alias{phasing}
\alias{phasing_f32}
\title{Tells you how to leave a circular path briefly and return at a different time}
\description{Tells you how to leave a circular path briefly and return at a different time. Use it to close an angular gap to another body.

The function \code{phasing_f32} does the same in single precision: it rounds each input to a 32-bit float and returns the result as a double.}
\usage{
phasing(r, phase, revs, mu)
phasing_f32(r, phase, revs, mu)
}
\arguments{
\item{r}{circular radius in \code{L}; finite and greater than zero.}
\item{phase}{target angular lead in rad; finite with magnitude less than mathematical \code{2 pi}; positive shortens the temporary period.}
\item{revs}{temporary-orbit revolution count; integer in \code{[1, 4294967295]}, dimensionless.}
\item{mu}{gravity strength in \code{L^3/t^2}; finite and greater than zero.}
}
\value{\code{Hohmann.dv1} and \code{dv2} are equal burn magnitudes in \code{L/t}; \code{tof} is total time in \code{t}.}
\section{Errors}{It fails when: An input breaks the limits above, the temporary period or other apsis is not positive, or a calculated value is not finite. The error has the class \code{ricemath_orbit_error}.}
\examples{
# See the README of the package for a complete example.
}
