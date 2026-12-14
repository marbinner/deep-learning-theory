---
type: assumption
summary: The trained network's output concentrates around its mean with moments of order a small parameter, and the loss is a finite-degree polynomial, has a bounded second derivative, or is 2-Hölder.
axis: [trajectory, objective]
source: "[[bahri2024explaining]]"
locator: "Theorem 1"
review: draft
---

Let $f_t(x)$ be the output of the network on the input $x$ after $t$ training steps, a random variable over the initialization of the weights, the draws of the training set and the optimization seed. Assume that for some $\varepsilon > 0$ and every $k \ge 2$,

$$\mathbb{E}\left[\left(f_t(x) - \mathbb{E}\, f_t(x)\right)^k\right] = O(\varepsilon),$$

and that the loss $\ell$ is a finite-degree polynomial, or has a bounded second derivative, or is 2-Hölder.

```quote
Let $\ell(f)$ be the test loss as a function of network output, ($L=\mathbb{E}\left[\ell(f)\right]$),
and let $f_{T}$ be the network output after $T$ training steps,
thought of as a random variable over weight initialization,
draws of the training dataset, and optimization seed. Further
let $f_{T}$ be concentrating with
$\mathbb{E}[\left(f_{T}-\mathbb{E}[f_{T}]\right)^{k}]=\mathcal{O}\left(\epsilon\right)\forall k\geq 2$. If $\ell$ is a finite-degree polynomial, or has bounded second derivative, or is 2-Hölder, then $\mathbb{E}\left[\ell(f_{T})\right]-\ell\left(\mathbb{E}\left[f_{T}\right]\right)=\mathcal{O}(\epsilon)$.
```

> [!notation]
> - $\varepsilon$ — the scale of the fluctuations of the trained network's output around its mean.

## Remarks

- The assumption is what makes a loss inherit the variance of the network output: a smooth loss evaluated at a fluctuating output differs from the loss at the mean output by a term of the order of the variance. [[bahri2024explaining]] state the three alternatives on the loss because each gives that conclusion by a different argument.
- The assumption is about the *output*, not about the parameters. The source states that the output concentrates with $O(n^{-1})$ over draws of a training set — proved for gradient descent and stochastic gradient descent with polynomial loss (Appendix C), with informal arguments more generally, and under the assumption that the optimisation procedure is sufficiently smooth — and with $O(m^{-1})$ in width, cited from earlier work (Section 2.1.2).
- The conditions on the loss are sufficient, not necessary: [[bahri2024explaining]] conjecture the result holds even more generally (Section 2.1), and give examples of non-smooth losses where it fails (Appendix C.3).
