---
type: result
summary: For a sample of n examples, with probability at least 1 minus delta every function in a class has risk at most its empirical risk plus a term growing with the log of the shattering coefficient; the ERM excess risk is at most twice it.
rigor: proved
kind: theorem
provenance: published
source: "[[vonluxburg2008statistical]]"
locator: "Equation (19), Section 5.5"
assumes: ["[[Supervised learning problem]]", "[[Hypothesis class]]", "[[Loss function]]", "[[Bounded loss on one example]]", "[[Sample size tending to infinity]]"]
independent-of: [initialization, algorithm]
quantity: ["[[Generalization gap (definition)]]"]
about: ["[[Uniform convergence]]"]
review: draft
---

Let the examples of a [[Supervised learning problem|supervised learning problem]] be drawn independently from $\mathcal{D}$, let $\mathcal{F}$ be a [[Hypothesis class|hypothesis class]] with [[Shattering coefficient of a function class|shattering coefficient]] $\Pi_{\mathcal{F}}$, and let $\ell$ be a [[Loss function|loss function]] with values in $[0, 1]$ ([[Bounded loss on one example]], with $C = 1$). Then for every $\delta \in (0, 1)$ and every function $f \in \mathcal{F}$, with probability at least $1 - \delta$ over the draw of the sample of $n$ examples,

$$R(f) \le \hat R(f) + \sqrt{ \frac{4}{n} \bigl( \log(2 \Pi_{\mathcal{F}}(n)) - \log \delta \bigr) },$$

where $\hat R$ is the [[Empirical risk|empirical risk]]. In particular the bound holds for the minimizer $f_n$ of the empirical risk over $\mathcal{F}$ returned by [[Empirical risk minimization]], and by the chain of inequalities of Section 4.3 its excess risk obeys

$$R(f_n) - \inf_{f \in \mathcal{F}} R(f) \le 2 \sqrt{ \frac{4}{n} \bigl( \log(2 \Pi_{\mathcal{F}}(n)) - \log \delta \bigr) } .$$

```quote
This can be achieved by setting the right hand side of (18) equal to some $\delta>0$, and then solving for $\epsilon$. As a result, we get the statement that with a probability at least $1-\delta$, any function $f\in\mathcal{F}$ satisfies [...] Note that the bound (19) holds for all functions $f\in\mathcal{F}$. On the one side, this is a strength of the bound, as it holds in particular for the function $f_{n}$ minimizing the empirical risk, which is what we wanted. [...] However, one can also interpret it as a weakness, since by taking into account more information about the function we are interested in, one could hope to get more accurate bounds.
```

> [!notation]
> - $\delta$ — the failure probability of the bound: it holds with probability at least $1 - \delta$.
> - $\varepsilon$ — the tolerance of the uniform convergence bound of Equation (18): the largest gap the bound controls.
> - $P$ — the probability of an event over the draw of the sample.

## Proof

In the source, by two steps. The chain of inequalities of Section 4.3 bounds the excess risk of the empirical risk minimizer by twice the largest gap over the class,

$$R(f_n) - \inf_{f \in \mathcal{F}} R(f) \le 2 \sup_{f \in \mathcal{F}} \lvert R(f) - \hat R(f) \rvert .$$

Equation (18) of Section 5.4 bounds the probability of that largest gap: symmetrization replaces the risk by the empirical risk on a ghost sample, the union bound runs over the effectively different functions the class realizes on the sample and the ghost sample, and the Chernoff bound gives the exponential factor,

$$P\bigl(\sup_{f \in \mathcal{F}} \lvert R(f) - \hat R(f) \rvert > \varepsilon\bigr) \le 2 \Pi_{\mathcal{F}}(2n) \exp(-n \varepsilon^2 / 4).$$

Setting the right-hand side of that bound equal to $\delta$ and solving for $\varepsilon$ gives Equation (19), which bounds $R(f) - \hat R(f)$ for each $f$ directly by the square root term; the theorem above composes it with the first step. The source writes the count of effectively different functions two ways: its prose at the symmetrization step says $\mathcal{N}(\mathcal{F},n) \le 2^{2n}$, while its display and Equation (18) say $\mathcal{N}(\mathcal{F},2n)$; the latter is the one consistent with a sample of $2n$ points, and it is the one this note keeps.

## Remarks

- The source states Equation (19) for every function in the class and notes that it holds in particular for the empirical risk minimizer; the excess-risk display is the source's chain of Section 4.3 composed with it. The source never writes the two as one display, and the constants are those of Equation (19).
- The source writes the empirical risk as $R_{\mathrm{emp}}$ and the shattering coefficient as `\mathcal{N}(\mathcal{F},n)`; here they are $\hat R$ and $\Pi_{\mathcal{F}}(n)$. Its tolerance is written `\varepsilon` and its failure probability `\delta`; here the accuracy of the statement is absorbed in $\delta$ and $\delta$ is the failure probability, as in Equation (19).
- The bound holds for every function in the class at once, so it applies to whatever [[Empirical risk minimization]] returns and to any other function of the class. It is distribution-free: the same $\Pi_{\mathcal{F}}(n)$ serves every distribution, which is what makes it broadly applicable and often loose for a particular distribution.
- The statement says nothing about the rate at which the bound vanishes. The source draws the conclusion that the term $\sqrt{\log(2\Pi_{\mathcal{F}}(2n))/n}$ tends to zero when the shattering coefficient grows polynomially (Section 5.5); the rate $O(\sqrt{\log n / n})$ is this note's own computation from Equation (19), not a statement of the source.
