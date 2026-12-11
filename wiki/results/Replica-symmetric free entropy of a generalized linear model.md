---
type: result
summary: In the proportional limit the expected free entropy converges to the extremum of the replica-symmetric potential; convergence in probability needs stronger assumptions.
rigor: proved
kind: theorem
provenance: published
source: "[[barbier2019optimal]]"
locator: "Theorem 1, Section 4.1; Supplementary Theorem 1; Corollary 1"
assumes: ["[[Generalized linear model (definition)]]", "[[Product prior on the signal]]", "[[Random design with independent entries]]", "[[Proportional growth of the sample and the input dimension]]"]
independent-of: [architecture, initialization, objective, algorithm]
quantity: ["[[Free entropy of a generalized linear model]]"]
about: ["[[Generalized linear model]]"]
models: ["[[Generalized linear model]]"]
review: draft
---

Let the data follow a [[Generalized linear model (definition)]] with a [[Product prior on the signal|product prior]] and [[random design with independent entries]], in the Bayes-optimal setting where the prior and the output channel that define the model also generated the signal and the labels. Let $h$ be its [[Free entropy of a generalized linear model|free entropy]]. In the proportional regime of [[Proportional growth of the sample and the input dimension]], the expected free entropy converges to the extremum of the [[Replica-symmetric potential of a generalized linear model|replica-symmetric potential]]:

$$h \to \sup_{q \in [0,\rho]} \inf_{r \ge 0} f_{\mathrm{RS}}(q, r) = \sup_{(q,r) \in \Gamma} f_{\mathrm{RS}}(q, r),$$

where $\Gamma$ is the set of critical points of the potential, the pairs $(q,r)$ with $q = 2\psi'(r)$ and $r = 2\omega\,\Psi'(q;\rho)$. The result holds under the hypotheses (h1)–(h4) of the source and either hypothesis (h5.a), that the additive Gaussian noise has positive variance, or (h5.b), that the output takes values in $\mathbb{N}$: this is Theorem 1 of the supplementary information. Theorem 1 of Section 4.1 states the case (h5.a) only. The hypotheses are that the prior has a finite third moment and at least two points of support; that the output function has a bounded moment of order greater than two; and that the output function is continuous almost everywhere in its first argument. Under the stronger assumptions on the prior and the output channel of Theorem 6 of the supplementary information, the random free entropy $(1/d)\log Z(y,X)$ concentrates around its expectation $h$ and therefore converges in probability to the same extremum.

> [!notation]
> - $\Gamma$ — the set of critical points of the replica-symmetric potential, at which the state evolution is at a fixed point.

```quote
Define $f_{n}\equiv\mathbb{E}f_{n}({\textbf{Y}},\mathbf{\Phi})=\frac{1}{n}\mathbb{E}\log\mathcal{Z}({\textbf{Y}},\mathbf{\Phi})$. Then the main theorem of this paper is stated as follows: #### Theorem 1 (Replica-symmetric free entropy) . Suppose that (h1)-(h2)-(h3)-(h4)-(h5.a) hold. Then, for the GLM (12), $$\lim_{n\to\infty}f_{n}={\adjustlimits{\sup}_{q\in[0,\rho]}{\inf}_{r\geq 0}}f_{\rm RS}(q,r)=\sup_{(q,r)\in\Gamma}f_{\rm RS}(q,r)\,.$$
```

## Proof

In the source, by the adaptive interpolation method ([[barbier2019optimal]], Section 4.2 and the supplementary information). The lower bound is obtained by choosing a constant interpolation of the signal-to-noise ratio, the upper bound by choosing the interpolating functions that solve the state-evolution differential equations, and the two bounds meet at the extremum of the potential. The proof rests on the Nishimori identities of the Bayes-optimal setting.

## Remarks

- The theorem is stated for the Bayes-optimal setting: the prior $\mathcal{P}$ and the output channel $\mathcal{P}_{\mathrm{out}}$ that define the free entropy are the ones that generated the signal and the labels, so the posterior is the true posterior. The source says the replica formula "relies on the Nishimori identities and does not hold out of the Bayes-optimal setting" (Section 4).
- The theorem gives the limit of the expectation $h$; the convergence in probability of the random free entropy needs the stronger concentration result of Theorem 6 of the supplementary information, which the source states under stronger hypotheses on the prior and the output channel (Section 2.1).
- Hypothesis (h5) of the source allows either additive Gaussian noise of positive variance or an output that takes countably many values; the theorem is stated for the model of Eq. (12) of the source, which adds a regularizing Gaussian noise of variance `\Delta` to the output function. The note above folds the two cases into its last sentence.
- The free entropy is minus the conditional entropy of the labels per dimension and, up to a constant, the mutual information per dimension, so the theorem is also a formula for the mutual information ([[barbier2019optimal]], Corollary 1).
