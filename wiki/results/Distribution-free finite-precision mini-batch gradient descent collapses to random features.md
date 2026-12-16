---
type: result
summary: "A distribution-free mini-batch gradient descent learner with coarse enough gradient precision implies that most targets in any prior have a random-feature representation of polynomial dimension."
rigor: proved
kind: theorem
provenance: published
source: "[[karchmer2025power]]"
locator: "Theorem 3.3 and Section 3.2"
assumes: ["[[Finite-precision mini-batch stochastic gradient descent]]", "[[Coarse gradient precision relative to batch size]]", "[[Squared-loss learning on deterministic source distributions]]", "[[Bounded output range of the differentiable model]]"]
uses: ["[[Average probabilistic dimension complexity]]"]
quantity: ["[[Average probabilistic dimension complexity]]"]
independent-of: [data, initialization]
about: ["[[Finite precision and statistical query bounds]]"]
review: draft
---

Let $T,B,p$ be integers and let $\rho\in(0,1]$ be a gradient precision satisfying $B\rho^{2}\ge\Omega(\log(Tp/\delta))$ for a parameter $\delta>0$. Let $\mathcal{C}$ be a class of targets $\mathcal{X}\to\{-1,1\}$ and let $\mu$ be a prior distribution over $\mathcal{C}$. Suppose a [[Finite-precision mini-batch stochastic gradient descent]] method on a model whose outputs lie in $[-1,1]$, with $T$ steps, batch size $B$, $p$ parameters and precision $\rho$, learns every source distribution whose labels are given by a target in $\mathcal{C}$ to expected squared-loss risk at most $1/10$. Then for every $\varepsilon>0$ there is a distribution over embeddings of $\mathcal{X}$ into a space of dimension polynomial in $Tp/\rho^{2}$ such that, with probability at least $1-\delta$ over a target drawn from $\mu$, every input distribution is approximated to 0-1 loss at most $\varepsilon$ by a linear combination of the features. Equivalently, the [[Average probabilistic dimension complexity|average probabilistic dimension complexity]] of the class under the prior is polynomial in $Tp/\rho^2$.

```quote
Suppose there exists a learning algorithm $A_{\mathrm{bSGD}}$ that is a $\mathrm{bSGD}(T,c,b,p)$ method, and $\mathrm{err}(A_{\mathrm{bSGD}},\mathcal{D}_{f,\rho})\leq 1/10$ for every source distribution $\mathcal{D}_{f,\rho}\in\mathcal{D}_{\mathcal{F}}$ with respect to $\ell^{\rho}_{\mathrm{sq}}$. Then, there exists positive integer $d\leq\mathrm{poly}(Tp/c^{2})$ such that there exists a distribution $\mathcal{E}$ over embeddings $\phi:X\rightarrow\real^{d}$, such that for arbitrarily small constants $\epsilon,\delta>0$:

$$\Pr_{h\sim\mu}\left[\forall\rho:\ \Expectation_{\phi\sim\mathcal{E}}\left[\inf_{\mathbf{w}\in\real^{d}}\mathcal{L}^{\mathcal{D}_{h,\rho}}_{01}(\langle\mathbf{w},\phi\rangle)\right]\leq\epsilon\right]\geq 1-\delta$$

In other words, for any prior distribution $\mu$ over $\mathcal{C}$, $\mathrm{adc}_{\epsilon,\delta}(\mu)\leq\mathrm{poly}(Tp/c^{2})$.
```

> [!notation]
> - $\mathcal{C}$ — the class of target functions from the input space to $\{-1,1\}$; the source writes `\mathcal{F}`.
> - $\mu$ — a prior distribution over the target class.
> - $\varepsilon$ — the allowed 0-1 loss in the random-feature approximation.
> - $\delta$ — the failure probability over the target drawn from the prior.
> - $\rho$ — the gradient precision; the source writes it `c`.

## Remarks

- The source writes the batch size as `b` and the gradient precision as `c`; this note writes $B$ and $\rho$.
- The source proves the theorem by converting the mini-batch method into a statistical query algorithm with $Tp$ queries and tolerance $\rho/8$ (Theorem 3.4, citing Theorem 1c of [[abbe2021power]]), bounding the statistical query dimension by the number of queries, and relating the average probabilistic dimension complexity polynomially to the statistical query dimension (Theorem 4.1).
- The paper notes after Theorem 3.3 that the precision restriction is necessary: for fine precision $\rho<1/(8B)$, [[Fine-precision mini-batch gradient descent simulates PAC learning|Theorem 1a of Abbe et al.]] lets such a method learn parities, which would violate the statistical query dimension bound for parities.
- The statement is distribution-free over the data distribution and concerns fresh mini-batches; it does not make a claim about mini-batches drawn from one fixed sample or about full-batch gradient descent.
