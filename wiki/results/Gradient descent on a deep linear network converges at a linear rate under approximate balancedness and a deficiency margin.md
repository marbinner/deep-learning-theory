---
type: result
summary: Gradient descent on a deep linear network reaches the global minimum at a linear rate if the initial weights are approximately balanced and the initial map has a deficiency margin.
rigor: proved
kind: theorem
provenance: published
source: "[[arora2019convergence]]"
locator: "Theorem 1"
assumes: ["[[Whitened inputs]]", "[[Approximate balancedness]]", "[[Deficiency margin at initialization]]", "[[Hidden layers no narrower than the input or the output]]"]
uses: ["[[Deep linear network (definition)]]", "[[Input-output correlation matrix]]", "[[Deficiency margin]]"]
models: ["[[Deep linear network]]"]
about: ["[[Learning dynamics of deep linear networks]]"]
review: draft
---

Let a [[deep linear network (definition)|deep linear network]] with $L$ weight matrices satisfy [[hidden layers no narrower than the input or the output]] and [[whitened inputs]], and let $C$ be its [[input-output correlation matrix]]. Let the loss be

$$\mathcal{L}(\theta) = \frac{1}{2n} \sum_{i=1}^{n} \bigl\lVert y_i - W^{(L)} \cdots W^{(1)} x_i \bigr\rVert^2 .$$

Suppose the initial weights are [[approximate balancedness|$\delta$-balanced]] with

$$\delta = \frac{\mu^2}{256 \, L^3 \, \lVert C \rVert_{\mathrm{F}}^{2(L-1)/L}} ,$$

and that the initial end-to-end matrix has [[deficiency margin at initialization|deficiency margin]] $\mu > 0$ with respect to $C$. If the learning rate satisfies

$$\eta \le \frac{\mu^{(4L-2)/L}}{6144 \, L^3 \, \lVert C \rVert_{\mathrm{F}}^{(6L-4)/L}} ,$$

then for every target accuracy $\varepsilon > 0$ and every number of iterations

$$T \ge \frac{1}{\eta \, \mu^{2(L-1)/L}} \log \frac{\mathcal{L}(\theta_0)}{\varepsilon} ,$$

the loss after $T$ iterations of gradient descent is at most $\varepsilon$.

> [!notation]
> - $\varepsilon$ — the target accuracy of the training loss.
> - $T$ — the number of iterations of gradient descent.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Proof

In the source, Section 3.2.2, with the complete proof of the lemma it rests on in Appendix D.2. The key lemma bounds the decrease of the loss at one step below a positive multiple of the squared gradient, with the factor given by the smallest singular value of the end-to-end matrix; the deficiency margin is preserved along the trajectory, which keeps that singular value at least $\mu$; summing the resulting geometric decay gives the bound.

## Remarks

- The allowed learning rate falls with depth and with the size of the target, so the bound is not uniform over depths.
- The theorem guarantees that the loss reaches any accuracy, not which of the global minima is reached, and not how the modes are learned on the way.
- The source shows that both conditions are necessary in the sense that violating either can make gradient descent fail to converge, and it gives examples in its Appendix C.
- The source counts depth and samples with letters that this wiki uses for other quantities; they are $L$ and $n$ here.
