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

```figure
id: least-squares-critical-batch-size
title: The critical batch size *B*⋆ against the number of samples *D*, for the capacity exponent *a* and the source exponent *s*
about: The two regimes of the formula of Corollary 2 of Zhang, Morwani, Vyas, Wu, Zou, Ghai, Foster and Kakade, "How Does Critical Batch Size Scale in Pre-training?" (arXiv 2410.21676, ICLR 2025, Section 4.2), drawn in the symbols of this note: the critical batch size is 1 when s <= a and grows as D^(1 − a/min{s, 2a+1}) when s > a, up to a constant factor written here as 1. The exponent p = 1 − a/min{s, 2a+1} lies between 0 and 1/2, as the source's informal Corollary 1 states for the variance-dominated case, so the curve is a straight line of slope p on these logarithmic axes. The number of samples D runs over 2 to 2^20, the capacity exponent a over 1.1 to 4 and the source exponent s over 1.1 to 4; the horizontal line stands at B⋆ = 1, the value of the bias-dominated regime s <= a.
x: number of samples *D* | 2 .. 1048576 | log
y: critical batch size *B*⋆ | 0.5 .. 1200 | log
control: a | capacity exponent *a* | 1.1 .. 4 step 0.1 | 2.5
control: s | source exponent *s* | 1.1 .. 4 step 0.1 | 3.5
let: p = 1 - a / min(s, 2 * a + 1)
series: *B*⋆ | if(s > a, x^p, if(s > a - 0.05, 1, nan))
rule: y = 1 | *B*⋆ = 1, the bias-dominated regime s <= a
```

> [!notation]
> - $B^\star$ — the critical batch size of the source's Corollary 2, its 20%-overhead definition (Definition 1 of [[zhang2024does]]), as in this note's `assumes`.
> - $D$ — the number of training samples; the wiki reserves $n$ for the number of training examples.
> - $\gamma$ — the constant learning rate of minibatch SGD; the wiki reserves $\eta$ for the learning rate.
> - $a$ — the capacity exponent of the input covariance, $s$ the source exponent of the target (as in the `assumes` note).
> - $N$ — the model size of the source's transformer experiments, in millions of parameters; the wiki reserves $p$ for the number of trainable parameters.

## Proof

The source proves Theorem 3 in Appendix G, motivated by the analysis of Zou et al. (2023), and states and discusses Corollary 2 in Section 4.2, where it is derived by optimizing the bound of Theorem 3 over $\gamma$ and $B$.

## Remarks

- The result is one algorithm on one solvable model: constant learning rate, one pass over the data, averaged iterates, Gaussian inputs, and power-law conditions on the covariance and on the target. The measured exponent of $0.47$ on transformers ([[zhang2024does]], Sections 3.2 and 3.3) is a fit over models from 85M to 1.2B parameters, and the source keeps it apart from this corollary: its fits are $B^\star = 93.20\,N^{0.47}$ against the model size under compute-optimal scaling (Section 3.2) and $B^\star = 621.341\,N^{0.087}$ at a fixed data size (Section 3.3), while its statement of the tokens exponent $B^\star = 22.91\,D^{0.47}$ is in Appendix E (Table 7), at the 20%-overhead definition of the critical batch size.
- The source says the well-specified Gaussian data can be relaxed to misspecified cases under fourth-moment conditions, following Zou et al. (2023) (Section 4.2).
- The corollary speaks of the batch size that minimizes sequential runtime without sacrificing the rate; with $s \le a$ the answer is $B^\star = 1$, so "larger batches stop reducing the number of steps" is not a law of every setting but of the variance-dominated one.