---
type: assumption
summary: The spectrum is estimated by running Lanczos quadrature for a small number of iterations from one starting vector, not by diagonalizing the Hessian.
axis: regime
source: "[[papyan2018full]]"
locator: "Appendix C.2"
review: draft
---

The density of the spectrum is approximated by Lanczos quadrature: the algorithm is run for a number of iterations of the order of a hundred from a single starting vector, the Ritz values it produces are replaced by Gaussian bumps to give a density at a fixed number of points on the axis, and the operator is normalized first and the result denormalized afterwards. Where the number of outliers is assumed, the top eigenvalues are located separately by deflation and the quadrature is run on the deflated operator.

```quote
We then approximate the spectrum using $\textsc{LanczosApproxSpec}(A,M{=}128,K{=}1024,n_{vec}{=}1,\kappa{=}3)$.[...] Finally, we denormalize the spectrum into its original range (which is not $[-1,1]$). Optionally, we apply the above steps on a rank-$C$ deflated operator obtained using $\textsc{SubspaceIteration}(A,C,T{=}128)$.
```

## Remarks

- This is a condition on the size at which a spectrum can be read and not on the network: it is what makes the observations of [[The Hessian spectrum of a deep network is a dense bulk plus a few isolated outliers]] and of [[Spectrum of the second moment matrix of a trained network has outliers and two bulks]] statements about an estimate.
- [[sagun2017empirical]] diagonalizes the Hessian of a network of about 5,000 parameters exactly, through Hessian-vector products to machine precision, so its statements are outside this assumption. [[ghorbani2019investigation]] keeps the reorthogonalization step of Lanczos and validates its estimator to $10^{-14}$ on a model with 15,910 parameters.
- [[papyan2018full]] reports that an apparent gap in a spectrum between $10^{-5}$ and $10^{-4}$ at a small sample size comes from too few iterations and not from the operator, so a gap of that order is no evidence of an outlier.