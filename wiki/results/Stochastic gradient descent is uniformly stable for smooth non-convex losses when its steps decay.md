---
type: result
summary: With decaying step sizes, stochastic gradient descent on a smooth non-convex loss is uniformly stable, and its stability grows with the number of steps only as a power below one.
rigor: proved
kind: theorem
provenance: published
source: "[[hardt2016train]]"
locator: "Theorem 3.12"
assumes: ["[[Stochastic gradient descent (definition)]]", "[[Training set drawn independently from the data distribution]]", "[[Lipschitz loss in the parameters]]", "[[Lipschitz gradient of the loss on every example]]", "[[Loss values in the unit interval]]", "[[Learning rate that decays at most as c over the step]]"]
independent-of: [target, architecture, initialization, regime]
quantity: ["[[Uniform stability parameter]]"]
about: ["[[Algorithmic stability]]"]
review: draft
---

Run [[Stochastic gradient descent (definition)|stochastic gradient descent]] on $n$ examples drawn i.i.d. from $\mathcal{D}$, with a batch of one example drawn uniformly at random at every step, for $T$ steps. Let the loss take [[Loss values in the unit interval|values in the unit interval]], be [[Lipschitz loss in the parameters|Lipschitz in the parameters with constant $G$]] and have a [[Lipschitz gradient of the loss on every example|Lipschitz gradient in the parameters]], for every example, and let the step sizes be [[Learning rate that decays at most as c over the step|non-increasing and at most $c/t$]]. Then the [[Uniform stability parameter|uniform stability parameter]] of the algorithm satisfies

$$\varepsilon_{\mathrm{stab}} \le \frac{1 + 1/(\Lambda c)}{n-1} \bigl(2cG^2\bigr)^{\frac{1}{\Lambda c+1}} T^{\frac{\Lambda c}{\Lambda c+1}} ,$$

so that, up to constants that depend on $G$, $\Lambda$ and $c$, the stability parameter is at most of order $T^{1 - 1/(\Lambda c+1)}/n$. For $T$ growing slower than $n^{1+1/(\Lambda c)}$ it still falls to zero.

```quote
Assume that $f(\cdot;z)\in[0,1]$ is an $L$-Lipschitz and $\beta$-smooth loss
function for every $z.$ Suppose that we run SGM for $T$ steps with
monotonically non-increasing step sizes $\alpha_{t}\leq c/t.$ Then, SGM has
uniform stability with

$$\epsilon_{\mathrm{stab}}\leq\frac{1+1/\beta c}{n-1}(2cL^{2})^{\frac{1}{\beta c+1}}T^{\frac{\beta c}{\beta c+1}}$$

In particular, omitting constant factors that depend on $\beta,$ $c,$ and $L,$ we get

$$\epsilon_{\mathrm{stab}}\lessapprox\frac{T^{1-1/(\beta c+1)}}{n}\,.$$
```

> [!notation]
> - $T$ — the number of steps of the algorithm.
> - $c$ — the constant of the step-size schedule: the step size is at most $c/t$.

## Proof

In the source, in the proof of Theorem 3.12. The argument first fixes a time $t_0$ before which the example on which the two samples differ has not been visited, so that the two runs coincide until $t_0$; the probability that it has been visited by then is at most $t_0/n$ (Lemma 3.11). After $t_0$ the growth recursion of Lemma 2.5 gains $2\eta_t G/n$ in expectation at a step where the examples differ and is expanded by $1 + \eta_t \Lambda$ at a step where they agree, which gives a bound in terms of $t_0$ and $T$; minimizing over $t_0$ gives the bound. The source notes that the burn-in is what makes the non-convex case tractable.

## Remarks

- The source writes the step size `α_t`, the Lipschitz constant `L`, the smoothness constant `β` and the schedule constant `c`; the wiki writes $\eta_t$, $G$ and $\Lambda$, and keeps $c$.
- This is the case the source applies to neural networks: it says the number of steps can grow as a small power of the number of examples, which covers training for several epochs, and it argues that practices that shorten or smooth training are stability-promoting.
- The bound is in expectation over the sample and the algorithm and needs the loss to be smooth and Lipschitz; the source says nothing here about losses that are not, and it says gradient descent is not uniformly stable in the non-convex case.
- The stability it proves is a statement about the algorithm, not about the particular minimizer it reaches, which is what lets it apply when the optimization problem has many global minima.