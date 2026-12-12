---
type: paper
title: "Robust Estimation of a Location Parameter"
authors: ["Peter J. Huber"]
year: 1964
venue: "The Annals of Mathematical Statistics 35(1), 73-101"
doi: 10.1214/aoms/1177703732
summary: Introduces M-estimators for a location parameter, derives the minimax robust estimator for contaminated normal distributions, and gives the function that is now called the Huber loss.
review: draft
---

## What it shows

- It defines an M-estimator of a location parameter as a minimizer of $\sum_i \rho(x_i - T)$ over a non-constant function $\rho$, a class that contains the sample mean ($\rho(\tau) = \tau^2$), the sample median ($\rho(\tau) = |\tau|$) and maximum likelihood estimators ($\rho(\tau) = -\log g(\tau)$) (Section 1, p. 74, equation (M)).
- It studies the model in which a known fraction $\varepsilon$ of the observations is drawn from an arbitrary contaminating distribution and the rest from the standard normal, and also a Kolmogorov neighbourhood of the standard normal of radius $\varepsilon$ (Section 1, p. 73).
- It proves asymptotic normality of M-estimators for continuous convex $\rho$ (Lemma 4, Section 2), with an explicit asymptotic variance in terms of the derivative $\psi = \rho'$ (Section 2, p. 77).
- For the contaminated normal model it proves a saddlepoint: there is a least favourable distribution and a function such that the maximal asymptotic variance over the distributions in the model with zero bias ($\mathbb{E}_F \psi_0 = 0$) is attained at that distribution and minimized by that function, and the corresponding estimator is the maximum likelihood estimator for the least favourable distribution (Theorem 1, Section 5, p. 80).
- In the normal case the least favourable $\rho$ is quadratic near the origin and linear in the tails, $\rho(\tau) = \tfrac12 \tau^2$ for $|\tau| \le \delta$ and $\rho(\tau) = \delta |\tau| - \tfrac12 \delta^2$ for $|\tau| > \delta$, with $\delta$ determined by $\varepsilon$ (Corollary, Section 6, p. 82).
- It shows that this estimator minimizes the maximal asymptotic variance among all translation-invariant estimators, not only among M-estimators (Section 5, p. 82), and it bounds the bias under asymmetric contamination (Section 7, p. 82).
- It extends the argument to a general minimax theory for convex sets of distributions (Theorems 2 to 5, Section 8), to scale estimation (Section 10), to the joint estimation of location and scale (Section 11), and to a class of estimators in the spirit of U-statistics (Section 12).
- Table I gives upper bounds for the asymptotic variance of the estimator for the contaminated normal model and the value of $\varepsilon$ for which a given threshold is minimax (Section 6, p. 84).

> [!notation]
> - $T$ — the location parameter to be estimated, or an estimator of it.
> - $\rho$ — the function that an M-estimator minimizes, applied to the residual.
> - $\tau$ — a real argument of $\rho$; the source writes it `t`.
> - $g$ — the density of the assumed distribution in a maximum likelihood estimator.
> - $\varepsilon$ — the known fraction of contamination in the model of indeterminacy.
> - $\psi$ — the derivative of $\rho$, $\psi = \rho'$.
> - $F$ — a distribution in the model of indeterminacy.
> - $\delta$ — the threshold of the least favourable $\rho$ in the normal case; the source writes it `k`.

## Limits

- The theory is asymptotic: the paper says that questions of small-sample theory are not touched (Section 1, p. 75).
- The estimator is for a scalar location parameter, with extensions to scale and to the joint estimation of location and scale; the paper does not treat high-dimensional regression or deep networks.
- The contamination fraction $\varepsilon$ is assumed known, and the paper discusses the indeterminacy of location and scale under its models rather than estimating $\varepsilon$ (Section 1, p. 73).
- The function that is now called the Huber loss is introduced as the $\rho$ of an M-estimator; the paper does not use that name, and it does not discuss the loss as a scoring rule for probabilistic forecasts.
