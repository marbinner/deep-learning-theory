---
type: assumption
summary: The trained network's output concentrates around its mean with moments of order a small parameter, and the loss is a polynomial, has a bounded second derivative, or is 2-Hölder.
axis: [trajectory, objective]
source: "[[bahri2024explaining]]"
locator: "Theorem 1"
review: draft
---

Let $f_t(x)$ be the output of the network on the input $x$ after $t$ training steps, a random variable over the initialization of the weights, the draws of the training set and the optimization seed. Assume that for some $\varepsilon > 0$ and every $k \ge 2$,

$$\mathbb{E}\left[\left(f_t(x) - \mathbb{E}\, f_t(x)\right)^k\right] = O(\varepsilon),$$

and that the loss $\ell$ is a finite-degree polynomial, or has a bounded second derivative, or is 2-Hölder.

> [!notation]
> - $\varepsilon$ — the scale of the fluctuations of the trained network's output around its mean.

## Remarks

- The assumption is what makes a loss inherit the variance of the network output: a smooth loss evaluated at a fluctuating output differs from the loss at the mean output by a term of the order of the variance. [[bahri2024explaining]] state the three alternatives on the loss because each gives that conclusion by a different argument.
- The assumption is about the *output*, not about the parameters, and it is satisfied in the settings where the trained network is known to concentrate: draws of a large training set, and the large-width limit.
- The conditions on the loss are sufficient, not necessary: [[bahri2024explaining]] say they expect the conclusion to hold more generally, and give examples of non-smooth losses where it fails (Appendix C.3).
