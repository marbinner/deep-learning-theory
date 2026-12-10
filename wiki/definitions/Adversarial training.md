---
type: definition
kind: procedure
aliases: [Adversarially robust training]
summary: Training a classifier on adversarial examples generated from the training inputs during training, so that the loss is minimized against the perturbation set rather than on the clean inputs.
axis: algorithm
source: "[[madry2019towards]]"
locator: "Section 2, Eq. (2.1)"
review: draft
---

Let $\ell(\theta, x, y)$ be the loss on an example, $\mathcal{S}$ the set of allowed perturbations around each input, and $\mathcal{D}$ the data distribution. **Adversarial training** finds the parameters that minimize the worst-case loss over the perturbation set,

$$\min_\theta \rho(\theta), \qquad \rho(\theta) = \mathbb{E}_{(x, y) \sim \mathcal{D}} \left[ \max_{\delta \in \mathcal{S}} \ell(\theta, x + \delta, y) \right].$$

The inner maximization is the attack on the current model, the outer minimization the training. [[Fast gradient sign method|FGSM]] linearizes the inner problem and replaces each training example by its perturbed counterpart; [[Projected gradient descent adversary|projected gradient descent]] attacks it in several steps and trains on the result.

> [!notation]
> - $\mathcal{S}$ — the set of allowed perturbations around an input: the norm ball of radius $\varepsilon$ around $x$ that the adversary may move the input in, written $x + \mathcal{S}$ for the ball itself.
> - $\rho$ — the adversarial risk: the expected worst-case loss over the perturbation set, the quantity the training minimizes.
> - $\delta$ — the perturbation added to the input $x$ to make the adversarial example.
> - $\varepsilon$ — the radius of the perturbation set $\mathcal{S}$: the maximum change allowed to the input.
> - $\mathrm{sign}$ — the sign function, applied to a vector coordinate by coordinate: $+1$ for a positive entry, $-1$ for a negative one.

```quote
Next, we modify the definition of population risk $\mathbb{E}_{\mathcal{D}}[L]$ by incorporating the above adversary. Instead of feeding samples from the distribution $\mathcal{D}$ directly into the loss $L$, we allow the adversary to perturb the input first. This gives rise to the following saddle point problem, which is our central object of study: $$\min_{\theta}\rho(\theta),\quad\text{ where }\quad\rho(\theta)=\mathbb{E}_{(x,y)\sim\mathcal{D}}\left[\max_{\delta\in\mathcal{S}}L(\theta,x+\delta,y)\right]\;.$$
```

## Remarks

- The source writes the loss as `L` and the perturbation as `δ`; this page keeps $\delta$ for the perturbation and writes the loss as $\ell$ as elsewhere in the wiki. The guarantee the formulation gives holds against the attacks in $\mathcal{S}$ only: when $\rho(\theta)$ is small, the loss is small for every perturbation in $\mathcal{S}$, which the source states as a guarantee that no allowed attack fools the model ([[madry2019towards]], Section 3).
- [[goodfellow2015explaining]] trained on fast gradient sign examples before this formulation: the source's objective averages the cost `J` at the clean example and at its fast gradient sign perturbation, with the weight `α = 0.5` on the clean one; Madry et al. read the practice of replacing every training example by its FGSM-perturbed counterpart as the same saddle-point problem with a linearized inner maximization.
- The inner problem is not convex; Madry et al. report that its local maxima have well-concentrated loss values and use gradients at approximate maximizers as descent directions, which Danskin's theorem guarantees only for continuously differentiable functions ([[madry2019towards]], Section 3.3 and Appendix A).
