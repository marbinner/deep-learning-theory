---
type: concept
summary: "The degree of the first non-zero Hermite coefficient of a single-index target trained with the squared loss, which sets how many samples online SGD needs to find its direction."
home: "[[Feature learning]]"
prerequisites: ["[[Single-index models]]"]
frameworks: []
models: ["[[Single-index models]]"]
explains: []
status: partial
review: draft
---

> [!claim]
> The information exponent of a single-index target trained with the squared loss on Gaussian inputs is the degree of the first non-zero Hermite coefficient of its link, and it sets how many samples online SGD needs to find the direction: linear in the dimension when it is one, quasi-linear when it is two, and a power of the dimension when it is larger.

A single-index target depends on the input through one unknown direction. At a random initialization the correlation of the parameter with that direction is only of order $d^{-1/2}$, and the drift it induces on that correlation is of order $s^{\kappa-1}$ when the correlation is $s$ and $\kappa$ is the information exponent. The first non-zero term in the expansion of the population loss in the correlation therefore decides how long the search lasts. Ben Arous, Gheissari and Jagannath call the degree of that term the **information exponent** and prove that it sets the sample complexity of online SGD up to logarithmic factors ([[benarous2021online]]). The information exponent separates a direction found in linear time from one that needs a power of the dimension: the thresholds are linear, quasi-linear and polynomial in the dimension for exponent one, two and at least three (Theorem 1.3).

## Intuition

Put the parameter on the unit sphere and measure its correlation with the truth. A uniform random start has correlation of order $d^{-1/2}$: not zero, but microscopic. The population loss, as a function of the correlation, is flat at the equator if its first derivative vanishes there. The first non-zero derivative of order $\kappa$ makes the drift of the correlation of order $s^{\kappa-1}$ when the correlation is $s$, while the noise of the samples accumulates only as the square root of the number of steps.

The search phase lasts until the drift has accumulated enough to lift the correlation to a constant. For information exponent one the drift does not vanish at the equator, so the search takes a number of steps linear in the dimension. For exponent two the drift is proportional to the correlation, so growth from $d^{-1/2}$ to a constant costs a factor $\log d$. For exponent at least three the drift vanishes as $s^{\kappa-1}$ near the equator, so the search takes a power of the dimension. Once the correlation is of order one, the descent is fast and the exponent no longer matters: for $\kappa \ge 2$ it takes $O(d)$ further samples, and Section 1.4 gives the heuristic for all $\kappa$ ([[benarous2021online]]).

## The smallest model that shows it

Take standard Gaussian inputs and labels from a single-index target: a link function of one unknown direction, plus additive noise. Train with the squared loss. The population loss is then a function of the correlation alone, and its Taylor coefficients at the equator are minus twice the squared Hermite coefficients of the link. The first non-zero coefficient is the information exponent.

![[The information exponent of a single-index target is its first non-zero Hermite degree]]

A linear link, a ReLU or a sigmoid has a non-zero first Hermite coefficient, so its information exponent is one. The quadratic link of phase retrieval has a zero first coefficient and a non-zero second, so its exponent is two. A link that is itself a Hermite polynomial of degree $\kappa$ has exponent $\kappa$ ([[benarous2021online]], Section 2.1). The exponent is therefore a property of the population loss near the equator.

## Formal statement

The definition is stated for any rank-one estimation problem whose population loss depends on the parameter only through its correlation with the truth; the single-index model above is one instance.

![[Information exponent (definition)]]

The next two results give the upper and the lower bound on the sample size for the single-index case. They are the source's general theorems, applied through its Proposition 2.1, which shows that the single-index model on Gaussian inputs with the squared loss meets the source's Assumptions A and B.

![[Online SGD recovers a rank-one parameter at a sample size set by the information exponent]]

![[Online SGD fails below the information-exponent threshold]]

Together the two results say that the threshold on the number of samples is the same up to the logarithmic factors shown: above it online SGD recovers the direction, below it the correlation stays near zero.

## Evidence and limits

The results are asymptotic in the dimension and are for online SGD, which draws a fresh sample at every step. They do not say what several passes over a fixed sample do, and the source leaves finite-rank estimation and the unconstrained parameter space to future work ([[benarous2021online]], Section 1).

The upper bound holds in a narrow window of the source's step-size parameter, between the inverse of the sample-to-dimension ratio and its inverse square root; the lower bound holds for a wider range, as the source notes. The two bounds match up to a factor $(\log d)^2$, and the source expects the logarithmic factors to be unnecessary ([[benarous2021online]], Section 1.3).

The single-index statement is for Gaussian inputs and the squared loss. The exponent is a property of the population loss, so another loss or another input distribution gives another exponent; the source computes it for phase retrieval, generalized linear models, linear regression, online PCA, spiked tensor models and Gaussian mixtures in Section 2. The source does not prove the thresholds for deep networks or for targets that depend on several directions; the multi-index case is discussed below.

Beyond Gaussian inputs the source fixes information exponent one, since Gaussian-equivalence heuristics are used most in this regime ([[young2026when]], Section 1). Under any product law with independent bounded coordinates, [[young2026when]] prove that a spread target direction is learned by spherical online SGD at the Gaussian rate, with the incoherence of the iterates — the conjecture of Bruna et al. 2023 — proved for the first time for spherical SGD under any product law and any spread target ([[Spherical online SGD stays incoherent under product input laws]], [[Spherical online SGD learns a spread single-index target at the Gaussian rate under any product law]]). Symmetric laws drop the spread requirement to a dimension-free condition on the target's fourth-moment norm ([[Symmetric product laws learn every target whose direction is not concentrated on few coordinates]]); a sparse target with an activation whose derivative is concentrated in a bump shows the bound cannot be dropped for the normalized update ([[A sparse target with a bump-concentrated activation expels spherical online SGD]]), and convexity restores the signal there ([[Convexity restores the signal on the one-coordinate target under Rademacher inputs]]).

These bounds are for one neuron. Many neurons that see the same examples search in parallel, and the first one to find the direction is enough. By original work of this wiki, which no person has checked, a width that is a power of the dimension shortens the search for $\kappa\ge3$ only by the factor $(\log m)^{\kappa-2}$, whatever learning rates are fixed in advance ([[No learning rate schedule lets a wide network find a hidden direction in fewer fresh examples than a sharp count]]), and one explicit schedule attains the sharp constant ([[A learning rate that falls and then rises finds a hidden direction in the least possible number of fresh examples]]). For a fixed number of neurons the learning time stays random in high dimension ([[The time at which a few neurons find a hidden direction of information exponent three or more stays random in high dimension]]).

## Relation to other ideas

For a target that depends on several unknown directions, the analogue is the leap complexity of Abbe, Boix-Adserà and Misiakiewicz. They write that the leap complexity is related to the information exponent, but that the information exponent is a coefficient that only applies at initialization, while the leap complexity controls the whole learning trajectory through several saddles ([[abbe2023leap]], Section 1.3).

![[Online SGD recovers the directions of an orthogonal multi-index target]]

The information exponent is defined from the population loss, so it is a property of the target and the loss rather than of a trained network. The condition [[Single-index teacher with a Hermite expansion]] names the exponent for a single-index teacher and is used in results on what one gradient step learns.
