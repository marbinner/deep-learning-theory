---
type: paper
title: "Asymptotics of Random Feature Regression Beyond the Linear Scaling Regime"
authors: [Hong Hu, Yue M. Lu, Theodor Misiakiewicz]
year: 2024
venue: "arXiv preprint arXiv:2403.08160"
arxiv: "2403.08160"
summary: "Computes sharp asymptotics of random feature ridge regression on the sphere in polynomial scaling, showing staircase learning, the equal-exponent interpolation peak, and when the smaller size sets the degree."
review: draft
---

## What it shows

- For random feature ridge regression on the sphere, with $m$ random features and $n$ samples scaling as fixed powers of the input dimension with positive limiting ratios, the paper computes the asymptotic test error, training error and coefficient norm for every fixed penalty $\lambda>0$ (Theorem 1 and Definition 2). The expansion is at the level equal to the ceiling of the smaller exponent: the fit learns completely the polynomials of degree at most one less than the level and none of the part above the level; the part at the level itself is learned when both the width and the sample size grow faster than that power of the dimension, and not when their minimum divided by that power goes to zero. In the critical regimes there is a peak at interpolation.
- Away from critical scaling, the smaller size is the bottleneck: for distinct exponents with the smaller not an integer, the test error equals the squared norm of the projection of the target onto the harmonics above the degree equal to the floor of the smaller exponent ([[Random features ridge regression matches polynomial regression when the sample size and the width scale at different powers of the dimension]], Definition 2(2)-(3)).
- At equal exponents, including non-integer values between two consecutive integers, the test error is a different function: in the critical regime it depends on the penalty, the ratio $n/m$, the target and the activation, it is non-monotonic with a peak at the interpolation threshold $n=m$ that diverges as $\lambda\to 0$, and when the common exponent is below the level it reaches the projection norm only as $n/m\to 0$ or $n/m\to\infty$ ([[At equal power scaling the test error of random features ridge regression peaks at interpolation and differs from the projection]]). The paper reads its asymptotics as the trade-off $R(n,m)\approx\max\{R(n,\infty),R(\infty,m)\}$ (Section 1.1).
- Proves Gaussian covariate equivalence for the test error in the polynomial scaling (Theorem 2), and characterizes the approximation error of random features at finite width and kernel ridge regression at finite sample size in the same scaling (Theorems 3 and 4).

## Limits

- The asymptotic formulas hold for target functions whose high-degree spherical-harmonic coefficients are random with a prescribed variance, so the convergence is in $L^2$ over the target draw and says that typical targets follow the formula (Assumption 2 and Section 2.2). A pointwise statement for every fixed deterministic target sequence is left open by the authors in general, though they note that when the two exponents are distinct and both non-integer the earlier work [[mei2022hypercontractivity]] proves it.
- The penalty $\lambda>0$ is fixed while the sizes grow; the ridgeless limit $\lambda\to 0$ is taken afterwards, and whether the two limits commute is left open (Section 1).
- The results are for random features with fixed first-layer weights; they make no claim about training the features or about networks beyond the lazy linearization.
