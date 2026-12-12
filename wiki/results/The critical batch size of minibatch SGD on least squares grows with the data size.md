---
type: result
summary: "For minibatch SGD on well-specified Gaussian least squares with power-law conditions, the critical batch size that attains the optimal excess-risk rate in the fewest steps grows as a power of the number of samples."
rigor: proved
kind: corollary
provenance: published
source: "[[zhang2024does]]"
locator: "Section 4.2, Theorem 3 and Corollary 2"
quantity: ["[[Critical batch size (definition)]]"]
assumes: ["[[Well-specified Gaussian regression with power-law capacity and source conditions]]", "[[One pass over the data in minibatches]]"]
independent-of: [architecture]
models: ["[[Linear regression]]"]
about: ["[[Critical batch size]]"]
review: draft
---

Under [[Well-specified Gaussian regression with power-law capacity and source conditions|power-law capacity and source conditions]], with minibatch stochastic gradient descent at a constant learning rate $\gamma \lesssim \min\{B/\operatorname{tr}(\Sigma), 1/\lVert\Sigma\rVert\}$ from $w_0 = 0$ and the average of the iterates as the estimate, for a fixed data size $D$ the expected excess risk of the estimate depends on the batch size $B$ and the learning rate $\gamma$ only through their ratio (Theorem 3). Optimizing this bound over $(\gamma, B)$ gives the [[Critical batch size (definition)|critical batch size]] that attains the optimal rate of the expected excess risk with the fewest steps $n = D/B$:

$$B^\star = 1 \quad \text{when } s \le a, \qquad B^\star \eqsim D^{1 - a/\min\{s,\, 2a+1\}} \quad \text{when } s > a,$$

with $\gamma^\star \eqsim 1$ in the first case and $0 < \gamma^\star \lesssim 1$ with $1 \le B^\star \le D$ in the second, where $D$ is the number of samples, $a$ the capacity exponent and $s$ the source exponent. When the bias error dominates ($s \le a$) the fastest estimate is the batch of one example; when the variance error dominates ($s > a$) the critical batch size grows as a power of the data size.

```quote
When $b\leq a$, the optimal hyper-parameters (that minimize the expected excess risk up to constant factors) are $\gamma^{*}\eqsim 1$ and $B^{*}=1$. [...] When $b>a$, the optimal hyper-parameters are $\gamma^{*}$ and $B^{*}$ such that $\displaystyle 0<\gamma^{*}\lesssim 1,\quad 1\leq B^{*}\leq D,\quad\gamma^{*}/B^{*}\eqsim D^{\frac{a}{\min\{b,2a+1\}}-1}.$ Therefore, the CBS is $B^{*}\eqsim D^{1-a/\min\{b,2a+1\}}$, which (along with $\gamma^{*}\eqsim 1$) allows mini-batch SGD output $\bar{\mathbf{w}}$ to attain the optimal rate of the expected excess risk (as data size $D$ grows) with the smallest number of steps $n$.
```

> [!notation]
> - $B^\star$ — the critical batch size of the source's Corollary 2, its 20%-overhead definition (Definition 1 of [[zhang2024does]]), as in this note's `assumes`.
> - $D$ — the number of training samples; the wiki reserves $n$ for the number of training examples.
> - $\gamma$ — the constant learning rate of minibatch SGD; the wiki reserves $\eta$ for the learning rate.
> - $a$ — the capacity exponent of the input covariance, $s$ the source exponent of the target (as in the `assumes` note).

## Proof

The source proves Theorem 3 in Appendix G, motivated by the analysis of Zou et al. (2023), and states and discusses Corollary 2 in Section 4.2, where it is derived by optimizing the bound of Theorem 3 over $\gamma$ and $B$.

## Remarks

- The result is one algorithm on one solvable model: constant learning rate, one pass over the data, averaged iterates, Gaussian inputs, and power-law conditions on the covariance and on the target. Its measured exponent of $0.47$ on transformers ([[zhang2024does]], Section 3.3) is a fit over models from 85M to 1.2B parameters and is not derived from this corollary; the source's fit $B^\star = 22.91\,D^{0.47}$ corresponds to exponents that satisfy $1 - a/\min\{s, 2a+1\} \approx 0.47$ for some $a, s$.
- The source says the well-specified Gaussian data can be relaxed to misspecified cases under fourth-moment conditions, following Zou et al. (2023) (Section 4.2).
- The corollary speaks of the batch size that minimizes sequential runtime without sacrificing the rate; with $s \le a$ the answer is $B^\star = 1$, so "larger batches stop reducing the number of steps" is not a law of every setting but of the variance-dominated one.