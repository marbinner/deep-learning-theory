---
type: result
summary: In random features regression with a Gaussian prior on the readout and no penalty, the limit of the posterior predictive variance stays finite where the limit of the risk of the ridge predictor diverges.
rigor: proved
kind: theorem
provenance: published
source: "[[baek2023asymptotics]]"
locator: "Propositions 1 and 2"
assumes: ["[[Linear target plus a Gaussian process]]", "[[Random features with a Gaussian prior on the readout]]", "[[Inputs uniform on the sphere]]", "[[Proportional asymptotics]]"]
independent-of: [initialization]
excludes: ["[[Double descent]]"]
quantity: ["[[Posterior predictive variance]]"]
models: ["[[Random features model]]"]
review: draft
---

Under [[linear target plus a gaussian process]], [[random features with a gaussian prior on the readout]], [[inputs uniform on the sphere]] and [[proportional asymptotics]], the expected posterior predictive variance of the readout converges in probability, as the input dimension grows, to a limit that

- is non-decreasing in the penalty $\lambda$, as Proposition 2 states it, and
- stays finite as $\lambda \to 0^+$ when the ratio of features to the input dimension equals the ratio of samples to it, $\psi_1 = \psi_2$.

The limit of the risk of the ridge predictor diverges at the same point: it does not stay finite as $\lambda \to 0^+$ when $\psi_1 = \psi_2$. The curve of the posterior variance against the model size therefore has no peak at the interpolation threshold, while the risk has.

```quote
Item 2, Proposition 2 deserves special attention, as it seems to suggest that there is no “double descent” in the asymptotics of $S^{2}$ when using an improper prior. This fact does not possess an operational meaning at any finite $N=n$, due to the ordering of the limits $N,n\to\infty$ and $\lambda\to 0^{+}$. [...] On the other hand, the asymptotic prediction for the frequentist risk does diverge when $\lambda\to 0^{+}$ and $\psi_{1}=\psi_{2}$.
```

## Proof

The source states Proposition 1, the limit of the expected posterior predictive variance through a pair of fixed point equations for two functions of a complex variable, in Section 3.1, and Proposition 2, its two properties, after it. Its proof of Proposition 1 is a sketch: it splits the expected variance into a training set error and a trace term, each of which it reduces to a quantity whose limit the source of [[linear target plus a gaussian process]] already has, and passes to the limit by way of two of that paper's propositions (Appendix A). Its proof of Proposition 2 is two sentences (Appendix A).

## Remarks

- The two items of Proposition 2 do not stand on the same footing. The second, the finiteness at $\psi_1 = \psi_2$, is proved in two sentences of Appendix A, by taking the limit of an auxiliary scalar of the fixed point equations as $\lambda \to 0$ with a formula the source of [[linear target plus a gaussian process]] supplies. The first, the direction in $\lambda$, is stated in the proposition as non-decreasing while the source's own proof of that item says the curve is decreasing in $\lambda$ and passing onto the limits, and its discussion in Section 4 says the asymptotic curve is non-increasing in $\lambda$ and draws a consequence from that. The source contradicts itself, and this note does not know which of the two it means.
- The source is explicit that the finiteness at $\psi_1 = \psi_2$ has no operational meaning at any finite size, because of the order of the limits in the number of samples, the number of features and the penalty. It reports in Section 3.3 that a simulation shows the numerical instability that the ordering suggests, and that the prediction holds for small $\lambda$.
- The limit is of the variance of the posterior and not of the error. That the posterior is well behaved says nothing about how far the predictor is from the target, which is what [[credible ball can be much wider than the risk]] and [[credible ball width matches the risk at the optimal penalty]] are about.
- The source writes the expected posterior predictive variance as `S_{RF}^2` and its limit as `S^2`; this wiki uses $S$ for the training sample, so neither symbol appears here.