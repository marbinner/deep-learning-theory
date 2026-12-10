---
type: result
summary: Let the objective function be drawn uniformly from all functions between two finite sets. Then the sequence of cost values any algorithm observes has the same law for every algorithm, so all algorithms perform equally well on average.
rigor: proved
kind: theorem
provenance: published
source: "[[alabert2014nfl]]"
locator: "Theorem 2.1, which states Theorem 1 of Wolpert and Macready [7]"
assumes: ["[[Uniform distribution over all functions of a finite search space]]"]
independent-of: [target, architecture, initialization, objective, algorithm, regime]
about: ["[[No free lunch theorems]]"]
uses: ["[[Observed-value sequence]]", "[[Performance measure (search)]]"]
review: draft
---

Let $\mathcal{X}$ and $\mathcal{Y}$ be finite sets and let the objective function $f$ be drawn uniformly from all functions from $\mathcal{X}$ to $\mathcal{Y}$, so every function has probability $|\mathcal{Y}|^{-|\mathcal{X}|}$. Let $A$ and $B_1$ be two [[Black-box search algorithm|search algorithms]] that make $m$ distinct evaluations, and let $A^m_{\mathcal{Y}}$ and $(B_1)^m_{\mathcal{Y}}$ denote the [[Observed-value sequence|observed-value sequences]] of the $m$ cost values that $A$ and $B_1$ observe. Then the law of $A^m_{\mathcal{Y}}$ is the same for every algorithm: for all $m$ and all sequences $y \in \mathcal{Y}^m$,

$$[P\times Q]\{(\omega,\theta):\ A_{\mathcal{Y}}^{m}(f(\omega),\theta)=y\}=[P\times Q]\{(\omega,\theta):\ (B_1)_{\mathcal{Y}}^{m}(f(\omega),\theta)=y\}.$$

No assumption is made on the algorithm beyond that it is a function of the points it has evaluated, and none on the performance measure: the equality holds for the whole distribution of observed values, so it holds for every [[Performance measure (search)|performance measure]] of that sequence.

> [!notation]
> - $\omega$ — an outcome of the probability space on which the target function is drawn.
> - $P$ — the probability law of the target function $f$.
> - $Q$ — the probability law of the algorithm's own randomness, if it has any.
> - $\delta$ — the Kronecker function: $\delta(i,j) = 1$ if $i = j$ and $0$ otherwise.

```quote
Assume that $\cal X$ and $\cal Y$ are finite sets. Let $f\colon\Omega\rightarrow{\cal Y}^{\cal X}$ be
a random variable that chooses functions $f(\omega)\in{\cal Y}^{\cal X}$ with the uniform discrete
probability law. [...]
Then, the law of $A_{Y}^{m}$ is the same for all algorithms. Precisely stated: let $A$ and $B$ be two algorithms;
then, for all $m\in\mathbb{N}$ and all $y\in{\cal Y}^{m}$,
$$[P\times Q]\{(\omega,\theta):\ A_{Y}^{m}(f(\omega),\theta)=y\}=[P\times Q]\{(\omega,\theta):\ B_{Y}^{m}(f(\omega),\theta)=y\}\ .$$
```

## Remarks

- The two algorithms are written $A$ and $B_1$; the source writes `$a$` and `$b$`, and $B_1$ stands for its `b` because $B$ is the batch size in this wiki.
- The restatement above is Theorem 2.1 of [[alabert2014nfl]], which attributes it to the theorem of Wolpert and Macready that first stated it; that original paper is closed access, so the quote here is the restatement in [[alabert2014nfl]]. [[igel2003recent]] states the same result as Theorem 2.1, in the equivalent form that the sum over all $f$ of $\delta(k,c(Y(f,m,A)))$ does not depend on the algorithm, where $\delta$ is the Kronecker function and $c$ a [[Performance measure (search)|performance measure]].
- The performance measure can be any function of the observed values, including the cost of the best point found ([[alabert2014nfl]], lines 167-178). The exchange of advantage is stated in two settings that the sources keep apart: over sets of objective functions, where [[alabert2014nfl]] states it against pure blind random search, an algorithm that performs better than blind search on a particular set of functions performs worse than random search in the mean on the complement (lines 233-237), and over sets of distributions, which is [[The exchange of advantage between two algorithms over the distributions of problems]] (Appendix A.2 of [[wolpert2020nfl]], lines 627-638).
- The uniform distribution over all functions is what makes the result hold; [[A set of functions closed under permutation is exactly the sets for which the equality holds]] characterizes the sets over which it survives.