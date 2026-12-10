---
type: result
summary: With probability at least one minus delta, every function in a class has risk at most its empirical risk plus a term that grows with the logarithm of the shattering coefficient.
rigor: proved
kind: theorem
provenance: published
source: "[[vonluxburg2008statistical]]"
locator: "Section 5.5, Eq. (19)"
assumes: ["[[Training set drawn independently from the data distribution]]", "[[Binary classification task]]", "[[Bounded loss on one example]]"]
independent-of: [architecture, initialization, algorithm, regime]
review: draft
---

Let the training sample of $n$ examples be drawn independently from a distribution $\mathcal{D}$ ([[Training set drawn independently from the data distribution]]), let the task be [[binary classification task|binary classification]] with a loss that takes values in $[0, 1]$ ([[Bounded loss on one example]], with $C = 1$), and let $\mathcal{F}$ be a class of binary functions with [[Shattering coefficient of a function class|shattering coefficient]] $\Pi_{\mathcal{F}}$. Then for every $\delta \in (0, 1)$, with probability at least $1 - \delta$ over the draw of the sample, every $f \in \mathcal{F}$ satisfies

$$R(f) \le \hat R(f) + \sqrt{ \frac{4}{n} \bigl( \log(2 \Pi_{\mathcal{F}}(n)) - \log \delta \bigr) } .$$

```quote
This can be achieved by setting the right hand side of (18) equal to some $\delta>0$, and then solving for $\epsilon$. As a result, we get the statement that with a
probability at least $1-\delta$, any function $f\in\mathcal{F}$ satisfies [...]
```

> [!notation]
> - $\delta$ — the failure probability of the bound: it holds with probability at least $1 - \delta$.

## Proof

In the source, in Sections 5.2 to 5.4: symmetrization replaces the risk by the empirical risk on a ghost sample, the union bound runs over the at most $\Pi_{\mathcal{F}}(2n)$ functions that the class realizes on the sample and the ghost sample, and the Chernoff bound gives the exponential factor; Section 5.5 rewrites the result in terms of $\delta$.

## Remarks

- The source writes the shattering coefficient as `\mathcal{N}(\mathcal{F},n)`; here it is $\Pi_{\mathcal{F}}(n)$.
- The bound holds for every function in the class at once, so it applies to the function that [[Empirical risk minimization]] returns, and to any other function of the class as well.
- The bound is distribution-free: the same $\Pi_{\mathcal{F}}(n)$ serves every distribution. This is what makes it broadly applicable and often loose for a particular distribution.
- The constant $4$ is the one the source's derivation gives; other derivations give other constants, which the source says differ in the constants and in the way capacity is measured.
