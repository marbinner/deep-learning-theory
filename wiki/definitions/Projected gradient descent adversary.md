---
type: definition
kind: procedure
aliases: [PGD attack, PGD adversary]
summary: The attack that takes steps of the sign of the gradient of the loss in the input, projected back into the perturbation ball after every step, from random starts in the ball.
axis: algorithm
source: "[[madry2019towards]]"
locator: "Section 2.1"
review: draft
---

Let $\mathcal{S}$ be the set of allowed perturbations around $x$, written $x + \mathcal{S}$ for the ball itself, and $\Pi_{x + \mathcal{S}}$ the projection onto it. The **projected gradient descent adversary** with step size $\alpha$ iterates

$$x^{t+1} = \Pi_{x + \mathcal{S}}\left( x^t + \alpha \, \mathrm{sign}\bigl(\nabla_x \ell(\theta, x^t, y)\bigr) \right),$$

from a random start $x^0$ in the ball, for a number of steps; the adversarial example is the iterate of highest loss. Kurakin et al. introduced the same iteration as the basic iterative method, clipping each pixel back into the $\ell_\infty$ ball after every step with step size one on a $0$–$255$ pixel scale.

> [!notation]
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.
> - $\mathcal{S}$ — the set of allowed perturbations around an input: the norm ball of radius $\varepsilon$ around $x$ that the adversary may move the input in, written $x + \mathcal{S}$ for the ball itself.
> - $\Pi$ — the projection onto the perturbation ball: the map that clips the iterate back into $x + \mathcal{S}$ after every step.
> - $\alpha$ — the step size of the adversary: the size of each step in the direction of the sign of the gradient.
> - $\mathrm{sign}$ — the sign function, applied to a vector coordinate by coordinate: $+1$ for a positive entry, $-1$ for a negative one.

```quote
A more powerful adversary is the multi-step variant, which is essentially projected gradient descent (PGD) on the negative loss function $x^{t+1}=\Pi_{x+\mathcal{S}}\left(x^{t}+\alpha\operatorname{sgn}\left(\nabla_{x}L(\theta,x,y)\right)\right).$ [...] Clearly, all of these approaches can be viewed as specific attempts to solve the inner maximization problem in (2.1).
```

## Remarks

- Madry et al. report that restarted projected gradient descent finds local maxima of the inner problem whose losses are well concentrated, and argue that it is a universal first-order adversary: training against it makes a model robust against the other first-order attacks they try ([[madry2019towards]], Sections 3.1 and 3.2). The argument is experimental; the paper notes that isolated maxima with much larger loss may exist.
- Kurakin et al. add a targeted version, the iterative least-likely class method, which steps towards the class the network considers least likely ([[kurakin2017adversarial]], Section 2.3).
- The projection is what keeps the iterate in the ball: FGSM is the one-step version with no projection needed.
