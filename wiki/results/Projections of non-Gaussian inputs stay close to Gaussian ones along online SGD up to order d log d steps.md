---
type: result
summary: "Along online SGD from spread-out weights, the law of the projections of a fresh input on the current weights stays close to that for Gaussian inputs for up to a small constant times d log d steps, while the weights stay bounded."
rigor: proved
kind: theorem
provenance: published
source: "[[gheissari2025universality]]"
locator: "Theorem 1.4"
assumes: ["[[Class means plus independent noise coordinates with many moments]]", "[[Smooth loss of a fixed number of input projections]]", "[[Weights, teachers and class means spread over the coordinates]]", "[[One-pass SGD]]", "[[Learning rate of order one over the input dimension]]", "[[A number of online steps up to a small multiple of d log d]]"]
frameworks: ["[[Gaussian equivalence]]"]
models: ["[[Two-layer network]]", "[[Multi-index models]]"]
about: ["[[Effective dynamics of summary statistics]]"]
review: draft
---

Train by online SGD with $\eta = c_\eta/d$ and $c_\eta > 0$ on data whose noise has independent, not necessarily Gaussian coordinates, in the setting of [[The closed equations of online SGD do not depend on the noise distribution for spread-out weights]] with $\zeta < 1/8$. There is a constant $\varepsilon > 0$ that depends on $\zeta$ and $c_\eta$ only, such that the following holds for every radius $r$. Compare the run with a second run of SGD from the same start on a Gaussian mixture with the same means. With probability tending to one, for all steps up to $\varepsilon d \log d$ or until the weights of one of the two runs leave the ball of radius $r$, whichever comes first, the law of the projections of a fresh input on the current weights is close to the law of the projections of a Gaussian mixture input on the same weights. The largest distance over these steps tends to zero as $d \to \infty$.

The distance is the largest difference between the means of a function that is bounded by one together with its first three derivatives.

```quote
Let $\tau_{R}$ be the exit time of $\Theta_{\ell}$ from the $\ell_{2}$ ball of radius $R$ around $0$.
[...]
There exists $\varepsilon(\zeta,c_{\textsc{lr}})>0$ such that the following holds for all $\bm{\mu}\in\mathcal{D}_{\zeta}$, and step-size $\delta=\frac{c_{\textsc{lr}}}{d}$.
```

> [!notation]
> - $\varepsilon$ — a small positive constant that sets how many steps the theorem covers.
> - $r$ — the radius of a ball around zero in the space of the parameters.

## Proof

Sections 3 and 4 of the source: the largest coordinate of the weights grows at most by a factor that is exponential in the number of steps divided by $d$. After $\varepsilon d \log d$ steps this factor is a small power of $d$, and the central limit theorem still applies.

## Remarks

- **What it says and what it does not.** It is a statement about one input at a given step, and not that the runs on the two kinds of data stay close for so long. It gives no rate.
- The time $d \log d$ is the one that online SGD needs to leave a random start for targets of information exponent two. The constant $\varepsilon$ is small, so the theorem does not cover that escape.
- The weights may leave every bounded set within order $d$ steps, because the losses may grow like any polynomial. A penalty and a slower growth of the loss prevent this, as the source notes.
- The source presents this as a proof of the form of the deep Gaussian equivalence conjecture that concerns the weights of online SGD, under these conditions.
