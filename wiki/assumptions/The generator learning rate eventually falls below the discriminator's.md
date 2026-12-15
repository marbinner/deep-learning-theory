---
type: assumption
summary: The learning rate of the generator is eventually o of the learning rate of the discriminator, while both sequences sum to infinity and have finite sums of squares.
axis: algorithm
source: "[[heusel2017gans]]"
locator: "Assumption (A2), Eq. (1)"
review: draft
---

In the [[Two time-scale update rule]], the learning rates $a_n$ of the generator and $c_n$ of the discriminator are sequences over the step $n$ that satisfy

$$\sum_n a_n = \infty, \quad \sum_n a_n^2 < \infty, \quad \sum_n c_n = \infty, \quad \sum_n c_n^2 < \infty, \quad a_n = o(c_n),$$

so both rates decay to zero, neither decays too fast, and the generator's rate is eventually negligible next to the discriminator's.

```quote
To prove convergence of GANs learned by TTUR, we make the following assumptions (The actual assumption is ended by $\blacktriangleleft$, the following text are just comments and explanations): [...]

$\sum_{n}a(n)=\infty$, $\sum_{n}a^{2}(n)<\infty$,
$\sum_{n}b(n)=\infty$, $\sum_{n}b^{2}(n)<\infty$, $a(n)\ =\ \mathrm{o}(b(n))$$\blacktriangleleft$
```

> [!notation]
> - $a_n$ — the generator's learning rate at step $n$, as in [[Two time-scale update rule]].
> - $c_n$ — the discriminator's learning rate at step $n$, as in [[Two time-scale update rule]].

## Remarks

- The source writes the rates as $a(n)$ and $b(n)$, functions of the step; this note writes them as sequences $a_n$ and $c_n$, as the wiki writes the step-dependent quantities, renaming the discriminator's rate because `$b$` is reserved for the bias vector of a layer.
- The relation $a_n = o(c_n)$ is what makes the generator the slow player and the discriminator the fast one in the two time-scale stochastic approximation; without it the argument of [[The two time-scale update converges to a stationary local Nash equilibrium]] does not go through.
- The source notes that a two time-scale update is not ensured by solely adjusting the learning rates when the discriminator's update rule is a fixed relation between the two gradients (Appendix A4 of the source, on BEGAN): the condition is on the rates of the update rule, not on every training run of a GAN.