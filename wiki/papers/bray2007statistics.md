---
type: paper
title: "The statistics of critical points of Gaussian fields on large-dimensional spaces"
authors: [Alan J. Bray, David S. Dean]
year: 2007
venue: "Physical Review Letters 98(15):150201, 2007"
arxiv: "cond-mat/0611023"
doi: "10.1103/PhysRevLett.98.150201"
summary: Computes the average number of critical points of a Gaussian random field by their energy and their index, and finds that the typical index grows with the energy and that below a critical energy all critical points are minima.
review: draft
---

## What it shows

- Writes the average number of critical points of a centred Gaussian field on a Euclidean space of dimension `N`, with a translation-invariant covariance scaled by `N`, that have energy `N\epsilon` and index fraction `\alpha`, as an exponential in `N` with an explicit rate computed from a Kac–Rice integral and a saddle-point evaluation over the eigenvalue density of a Gaussian orthogonal ensemble (Eqs. (2)–(33)).
- Finds that the most probable index of a critical point is a monotone function of its energy: the most probable value of the shift of the semicircle increases as the energy decreases, while the most probable index fraction decreases, and the index fraction freezes at `\alpha=0` below a critical energy `\epsilon_c`, so that the typical critical points below it are local minima; above an upper threshold the typical critical points are local maxima (Eqs. (26)–(33) and the paragraph after Eq. (33)).
- Gives the small-index end of the relation in closed form, with the index fraction of order the three-halves power of the distance of the energy from the critical energy (Eq. (34)).
- Reports that the eigenvalue density of the Hessian at a critical point is Wigner's semicircle shifted by an amount set by the energy, and presents the whole calculation as a saddle-point evaluation of the constrained Coulomb gas (Eqs. (22)–(33)).

## Limits

The paper presents the calculation as a saddle-point evaluation of the mean number of critical points; it does not prove that the mean is attained by a typical field, and it gives no concentration result. The field is a Gaussian random field on a Euclidean space with a translation-invariant covariance, and it is not the loss of a network: there are no data, no target, no architecture and no optimizer in it. The paper treats the case of no confining potential; it says that the harmonically confined case, and the details of the calculation, will be published elsewhere. The paper does not state which covariance profile a trained network's loss would correspond to.
