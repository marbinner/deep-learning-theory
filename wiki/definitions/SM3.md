---
type: definition
kind: procedure
family: optimizer
summary: An adaptive optimizer that keeps one accumulator per set of a cover of the parameters and scales each step by the square root of the least accumulated maximal squared gradient over the sets covering it.
aliases: [Square-root of Minima of Sums of Maxima of Squared-gradients Method]
axis: algorithm
source: "[[anil2019memory]]"
locator: "Section 3, Algorithm 1 (SM3-I) and Section 3.1, Algorithm 2 (SM3-II)"
order: first
adaptive: yes
momentum: none
decoupled-weight-decay: no
state-per-parameter: 0
update-geometry: preconditioned
review: draft
---

**SM3**, short for Square-root of Minima of Sums of Maxima of Squared-gradients Method, is an adaptive optimizer of [[anil2019memory]] that keeps second-moment statistics over a cover of the parameters instead of per parameter, so that an adaptive method runs in $O(k)$ auxiliary memory rather than the $O(p)$ of [[AdaGrad (definition)|AdaGrad]], $p$ being the number of parameters and $k$ the number of sets of the cover. A cover is a collection of $k$ non-empty sets $S_r$ whose union is the set of all $p$ parameter indices; the sets may overlap. With $g_t$ the gradient at step $t$, as in [[Stochastic gradient descent (definition)|stochastic gradient descent]], the algorithm (SM3-I, Algorithm 1 of the source) starts from $\mu_0(r) = 0$ for every set and iterates

$$\mu_t(r) = \mu_{t-1}(r) + \max_{j \in S_r} g_t^2(j), \qquad \nu_t(i) = \min_{r:\, S_r \ni i} \mu_t(r), \qquad \theta_{t+1}(i) = \theta_t(i) - \eta \, \frac{g_t(i)}{\sqrt{\nu_t(i)}},$$

where the maximum is over the coordinates of the set $S_r$, the minimum is over the sets that cover the parameter $i$, $\eta$ is the learning rate, and the convention $0/0 = 0$ keeps the step finite when the accumulator is zero. The step divides each coordinate by the square root of the least accumulated maximum over the sets that cover it, a diagonal preconditioning as in [[AdaGrad (definition)|AdaGrad]], but read off $k$ accumulators rather than one per parameter; the source proves it is Online Mirror Descent with the diagonal preconditioner $\operatorname{diag}(\nu_t^{1/2})$ (proof of Proposition 1). A variant, SM3-II (Algorithm 2), resets the accumulators at every step and rebuilds them as maxima of $\mu_{t-1}(r) + g_t^2(i)$, and the experiments run this variant, as it performed slightly yet consistently better.

> [!notation]
> - $T$ — the number of steps of the run.
> - $r$ — an index over the sets of the cover, from $1$ to $k$.
> - $\beta_1$, $\beta_2$ — the decay rates of the two averages of [[Adam]], which the experiments of the source tune for every optimizer when applicable; the algorithm of Algorithm 1 has neither.
> - $\mu_t(r)$ — the accumulated sum, up to step $t$, of the maximal squared gradient entry over the set $S_r$; SM3-II resets it to $0$ at every step and rebuilds it.
> - $\nu_t(i)$ — the step-size accumulator of the parameter $i$: the least of the $\mu_t(r)$ over the sets that cover $i$.

```quote
We now present our memory-efficient adaptive optimization algorithm. As an abstraction, the algorithm employs a cover of the parameters: a collection of $k$ nonempty sets $\{S_{r}\}_{r=1}^{k}$, such that $S_{r}\subseteq[d]$ and $\cup_{r}S_{r}=[d]$. [...] The algorithm maintains a single variable for each set $S_{r}$ in the cover. Thus, the additional space it requires is $O(k)$ rather than the $O(d)$ required by standard adaptive methods. [...] for each set $S_{r}$ in the cover, the algorithm maintains a running sum, $\mu_{t}(r)$, of the maximal variance over all gradient entries $j\in S_{r}$. Next, for each parameter $i$, we take the minimum over all variables $\mu_{t}(r)$ associated with sets which cover $i$, denoted $S_{r}\ni i$. Thereafter, the learning rate corresponding to the $i$'th gradient entry is determined by taking the square-root of this minimum, denoted by $\nu_{t}(i)$. Accordingly, we name our algorithm the Square-root of Minima of Sums of Maxima of Squared-gradients Method, or in short, SM3.
```

## Remarks

- The source writes the parameters as `w_t`, its number of parameters as `d`, the accumulators as `\mu_{t}(r)` and `\nu_{t}(i)`; this note writes the parameters as $\theta$, their number as $p$ as the wiki does, and keeps the two accumulators under the source's symbols, because $\nu_t$ is the second-moment average of [[Adam]] and the $\mu_t(r)$ here are sums over sets, not averages over steps. The `[...]` of the quote leave out the sentences that follow the space bound and open the second paragraph of Section 3.
- The accumulators grow with the step and bound the accumulated squared gradients from above: the sequence $\nu_1(i), \nu_2(i), \ldots$ is monotonically increasing and $\nu_t(i) \ge \sum_{s=1}^{t} g_s^2(i)$ (Claim 2); SM3-II keeps its accumulator between the two, $\sum_{s=1}^{t} g_s^2(i) \le \nu'_t(i) \le \nu_t(i)$ (Proposition 3).
- The cover trades memory for bound and speed: adding sets always improves the convergence bound of Proposition 1 but worsens the space complexity and the runtime per step, which is $O(\sum_{r=1}^{k} |S_r|)$ (Section 3). When every parameter is its own set, $k = p$ and $S_i = \{i\}$, SM3 reduces to AdaGrad and its bound recovers AdaGrad's exactly (Section 3).
- In practice the cover is the slices of co-dimension 1 of the parameter tensors: the rows and columns of a matrix, which matches the observed activation patterns in gradients of embedding and intermediate layers and drops the memory of the second-moment statistics from $\Theta(mn)$ to $\Theta(m+n)$ for an $m \times n$ matrix (Section 4). The source argues informally that a cover compatible with the activation patterns makes the bound of SM3 of a similar order to AdaGrad's (Section 4).
- The convergence guarantee (Proposition 1) is for convex losses in online convex optimization, and translates to an $O(1/\sqrt{T})$ rate for the average iterate in stochastic convex optimization (Section 3); the source says that in this general setting the convergence of SM3 might be much worse, at least in theory, than AdaGrad's (Section 4).
- The source compares SM3 with [[Adafactor]]: Adafactor is only defined for matrix-shaped parameters while SM3 applies to tensors of arbitrary dimensions and to any predefined cover; Adafactor is in essence a fixed learning-rate algorithm, being a memory-constrained variation of Adam, while SM3 adapts its learning rates in a data-driven manner similar to AdaGrad; and SM3 comes with convergence guarantees in stochastic convex optimization (Section 4).
- The experiments run SM3-II on Transformer-Big on WMT'14 (where momentum was used for the compared optimizers; SM3 improved the BLEU score over Adam and Adafactor and, at double the batch size, outperformed Adafactor by roughly a factor of 2 in steps and wall-time), on BERT-Large (where SM3 worked as well as Adam and AdaGrad at a fixed batch size and scaled to batch size $2^{16}$), and on AmoebaNet-D on ImageNet against SGD with momentum, where Adam performed poorly (Sections 5.1 to 5.3). Algorithm 1 has no momentum term; the paper reports momentum for the WMT'14 comparison and for the ImageNet SGD baseline, but does not state a common momentum rule for all optimizers in all experiments.
- The source gives no weight decay in the algorithm; Appendix C reports a grid search over the learning rate and, for each optimizer when applicable, $\beta_1$ and $\beta_2$.