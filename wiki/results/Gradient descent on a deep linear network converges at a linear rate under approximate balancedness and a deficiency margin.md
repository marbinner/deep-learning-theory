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

```quote
Assume that gradient descent is initialized such that the end-to-end matrix $W_{1:N}(0)$ has deficiency margin $c>0$ with respect to the target $\Phi$, and the weights $W_{1}(0),\ldots,W_{N}(0)$ are $\delta$-balanced with $\delta=c^{2}\big/\big(256\cdot{N}^{3}\cdot\left\|\Phi\right\|_{F}^{2(N-1)/N}\big)$.
Suppose also that the learning rate $\eta$ meets:

$$\eta\leq\frac{c^{(4N-2)/N}}{6144\cdot{N}^{3}\cdot\left\|\Phi\right\|_{F}^{(6N-4)/N}}\text{~.}$$

Then, for any $\epsilon>0$ and:

$$T\geq\frac{1}{\eta\cdot{c}^{2(N-1)/N}}\cdot\log\left(\frac{\ell(0)}{\epsilon}\right)\text{\,,}$$

the loss at iteration $T$ of gradient descent — $\ell(T)$ — is no greater than $\epsilon$.
```

> [!notation]
> - $\varepsilon$ — the target accuracy of the training loss.
> - $T$ — the number of iterations of gradient descent.
> - $\mathrm{F}$ — the label of the Frobenius norm, in $\lVert \cdot \rVert_{\mathrm{F}}$.

## Proof

In the source, Section 3.2.2, with the complete proof of the lemma it rests on in Appendix D.2. The key lemma bounds the decrease of the loss at one step below a positive multiple of the squared gradient, with the factor given by the smallest singular value of the end-to-end matrix; the deficiency margin is preserved along the trajectory, which keeps that singular value at least $\mu$; the unrolled product of the one-step decreases is a power of one factor, and turning that factor into an exponential gives the bound on the number of iterations.

## Remarks

- The theorem is about the $\ell_{2}$ loss over $n$ training examples on whitened inputs, the loss the statement writes; with those inputs it is, up to a constant that does not depend on the weights, half the squared Frobenius distance from $C$, which is the target of the theorem. The source extends the notion of deficiency margin to any convex loss and says an analogous convergence result holds there for perfect balancedness and an infinitesimally small learning rate; it leaves approximate balancedness and discrete updates in that general setting to future work.
- The allowed learning rate falls with depth and with the size of the target, so the bound is not uniform over depths.
- The theorem bounds the loss at iteration $T$; it says nothing about which global minimum the weights end at, or about the order in which the directions of the data are learned on the way.
- The source shows that both conditions are necessary in the sense that violating either can make gradient descent fail to converge, and it gives examples in its Appendix C for networks of even depth with all the input, output and hidden dimensions equal, one of those for non-stationary initializations only.
- Both conditions hold in the special case of linear residual networks, uniform widths and identity initialization, when the distance from the target to the identity is less than $0.5$; the source says this strengthens one of the results of Bartlett et al. 2018.
- For scalar regression, balanced initialization meets both conditions with constant probability over the randomness of the initialization, and gradient descent then converges at a linear rate; the source states this as its Theorem 2.
- The source counts depth and samples with letters that this wiki uses for other quantities; they are $L$ and $n$ here.
