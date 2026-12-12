---
type: result
summary: With the second-moment decay rate held fixed below one, the no-momentum convergence bound of Adam does not tend to zero, and the source states that Adam with its default parameters does not converge.
rigor: heuristic
provenance: published
source: "[[defossez2020simple]]"
locator: "Theorem 2, Section 4.3"
assumes: ["[[Adam]]", "[[Smooth stochastic objective with almost surely bounded gradients]]", "[[Infinite training time]]"]
independent-of: [data, target, architecture, initialization]
about: ["[[Convergence of Adam]]"]
uses: ["[[Adam and Adagrad converge to a critical point at a rate that decays like the inverse square root of the number of steps up to a logarithm]]"]
review: draft
---

Under the conditions of the no-momentum convergence bound of [[defossez2020simple]] — $\beta_1 = 0$, step size $\alpha_n = \alpha\sqrt{(1-\beta_2^n)/(1-\beta_2)}$, and a smooth objective bounded below with almost surely bounded stochastic gradients ([[Smooth stochastic objective with almost surely bounded gradients]]) — run [[Adam]] with a second-moment decay rate $\beta_2 < 1$ held fixed, as in the default second-moment setting. Then the right-hand side of the bound does not tend to zero as the number of steps $N$ grows: it keeps the term $-E \log \beta_2$, which is positive and constant in $N$. The bound tends to zero only if the step size tends to zero and the second-moment decay rate tends to one with the horizon, in which case it takes the form of the Adagrad bound. The source states the conclusion in words: with its default parameters, Adam will not converge.

```quote
Our analysis highlights an important fact: Adam is to Adagrad like constant step size SGD is to decaying step size SGD. While Adagrad is asymptotically optimal, it also leads to a slower decrease of the term proportional to $F(x_{0})-F_{*}$, as $1/\sqrt{N}$ instead of $1/N$ for Adam. During the initial phase of training, it is likely that this term dominates the loss, which could explain the popularity of Adam for training deep neural networks rather than Adagrad. With its default parameters, Adam will not converge. It is however possible to choose $\alpha$ and $\beta_{2}$ to achieve an $\epsilon$ critical point for $\epsilon$ arbitrarily small and, for a known time horizon, they can be chosen to obtain the exact same bound as Adagrad.
```

## Derivation

The bound of [[Adam and Adagrad converge to a critical point at a rate that decays like the inverse square root of the number of steps up to a logarithm]] is

$$\mathbb{E}\bigl[\lVert \nabla_\theta \mathcal{L}(\theta_\tau) \rVert^2\bigr] \le \frac{2G\,(\mathcal{L}(\theta_0) - \mathcal{L}_\star)}{\alpha N} + E\Bigl(\frac{1}{N}\log\Bigl(1 + \frac{G^2}{(1-\beta_2)\xi}\Bigr) - \log(\beta_2)\Bigr),$$

with $E = 4pG^2/\sqrt{1-\beta_2} + \alpha pGU/(1-\beta_2)$. The first term tends to zero as $N$ grows when the constant $\alpha$ of the schedule is held fixed. The second term contains $-E\log(\beta_2)$, which is positive and independent of $N$ when $\beta_2$ is held fixed below one, so the bound cannot tend to zero. To make it tend to zero, the source takes the step size scale to decay like $N^{-1/2}$ and $\beta_2 = 1 - 1/N$, which turns the bound into the Adagrad bound up to a constant. This is the source's derivation in Section 4.3, and the sentence quoted above states its conclusion about the defaults.

## Remarks

- This is a statement about the bound, not a counterexample: it says that the analysis gives no vanishing bound for a fixed second-moment decay rate below one, and the source states that Adam will not converge with its default settings. It does not exhibit a problem on which the default Adam fails; the counterexamples of [[reddi2018convergence]] do that in the convex setting.
- The bound is the no-momentum bound, with $\beta_1 = 0$ and the step size schedule $\alpha_n$; the source's sentence about the default parameters is its conclusion from that bound, not a separate theorem for the default first-moment decay rate.
- The statement is asymptotic: it is about the limit of the number of steps going to infinity ([[Infinite training time]]), and it says nothing about a finite run.
- The source contrasts Adam with Adagrad: the best rate of the bound is reached by Adam with a step size that decays like $N^{-1/2}$ and a second-moment decay rate that tends to one, the same shape as Adagrad, which is why the source calls the two "twins" in this finite-horizon analysis.
