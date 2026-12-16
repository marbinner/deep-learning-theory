---
type: result
summary: "On a three-point uniform target, a generator with enough capacity for all three modes collapses its three atoms onto one mode under best-response training and jumps to a different mode each iteration."
rigor: proved
kind: theorem
provenance: published
source: "[[arora2017generalization]]"
locator: "Theorem C.2, Appendix C"
assumes: ["[[Three-point uniform target on a circle]]", "[[Best-response training]]", "[[Three generator points start at angle zero]]", "[[Three-point best-response objectives]]"]
shows: ["[[Mode collapse]]"]
about: ["[[Mode collapse]]", "[[Generative adversarial networks]]", "[[Min-max optimization]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

Let the target be the [[Three-point uniform target on a circle|three-point uniform distribution]], with probability $1/3$ at each of the angles $0$, $2\pi/3$ and $4\pi/3$. The generator has parameters $\theta=(\theta_1,\theta_2,\theta_3)\in[0,2\pi)^3$ and generates the uniform distribution on the three points at angles $\theta_1,\theta_2,\theta_3$. The discriminator has parameters $\psi=(\psi_1,\psi_2,\psi_3)\in[0,2\pi)^3$ and

$$D_\psi(\tau) = \frac{1}{3}\sum_{j=1}^{3}\exp\left(-10\,\operatorname{dist}(\tau,\psi_j)^2\right),$$

where $\operatorname{dist}$ is the angular distance on the circle. Run [[Best-response training]] from $\theta^0=(0,0,0)$, with the discriminator maximizing the difference between its expected score on the target and on the generator, and the generator maximizing its expected score under the resulting discriminator. Then at every iteration:

1. the three generator points are equal to each other, $\theta_1^t=\theta_2^t=\theta_3^t$;
2. $\theta_1^t$ is within $0.1$ of one of the three true points $\{0,2\pi/3,4\pi/3\}$, and the closest true point is different from the one at the previous iteration.

The generator starts with all three points at angle $0$, so it already misses two of the three target modes, and each best-response step moves the collapsed cluster to a different single mode rather than spreading mass over all three, even though the true distribution is representable by choosing $\theta=(0,2\pi/3,4\pi/3)$.

> [!notation]
> - $\psi$ — the discriminator's three angular parameters; the source writes them `\phi`.
> - $D$ — the discriminator function, mapping an angle to its score.
> - $\tau$ — an angle at which the discriminator is evaluated.
> - $\operatorname{dist}$ — the angular distance between two angles on the circle.

```quote
Suppose the generator and discriminator are described as in Example 2, and $\theta^{0}=(0,0,0)$, then we have: (1) In every iteration the three points for generator $\theta^{i}_{1,2,3}$ are equal to each other. (2) In every iteration $\theta^{i}_{1}$ is $0.1$-close to one of the true points $\{0,2\pi/3,4\pi/3\}$, and its closest point is different from the previous iteration.
```

## Proof

The source proves the theorem by induction on the iteration, using its Claim 1: if the three generator points are equal and within $0.1$ of one true point, then the optimal discriminator's three centers lie within $0.05$ of the other two true points, with at least two centers near one of them (Appendix C). The generator's next best response puts all three points at the unique maximum of that discriminator, which is within $0.1$ of the true point carrying at least two discriminator centers and differs from the previous one.

## Remarks

- The source notes that the example is very similar to the mode-collapse problem discussed in the NIPS 2016 GAN tutorial (Appendix C). Its point is that lack of convergence is not caused by insufficient generator capacity: the generator can represent the three-point target exactly, yet the best-response update assigns all of its mass to one point.
- The source writes the generator parameters as `\theta` and the discriminator parameters as `\phi`; this note translates the latter to $\psi$ to avoid the wiki's $\varphi$ for activation functions and declares $\psi$ above. The formula for $D_\psi$ is Definition 5 of the source, written with the source's angular distance `d`.
- The theorem concerns exact best responses, not gradient descent. It shows that the cycling is possible in a game with a finite generator and discriminator; whether gradient-based training or a larger discriminator avoids it is separate.
