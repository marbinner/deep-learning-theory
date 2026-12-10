---
type: result
summary: Sampling a transformation from the augmentation distribution and descending the resulting stochastic gradient is empirical risk minimization for the orbit-averaged loss.
rigor: proved
kind: theorem
provenance: published
source: "[[chen2020group]]"
locator: "Section 3.1, Equations (3)–(5)"
assumes: ["[[Orbit-averaged loss]]"]
independent-of: [data, target, architecture, initialization, algorithm, regime]
about: ["[[Data augmentation theory]]"]
review: draft
---

Let $G$ act on the input space and let each stochastic-gradient step draw a transformation $g$ independently from $\mathbb{Q}$; $g_{i,t}$ is that drawn transformation when it is applied to example $i$ at step $t$. The update that applies $g_{i,t}$ to each input in a minibatch is exactly the stochastic-gradient update for the empirical risk of the [[Orbit-averaged loss|orbit-averaged loss]]

$$\bar\Phi(\theta,x_i)=\int_G \Phi(\theta,gx_i)\,\mathrm{d}\mathbb{Q}(g).$$

Thus augmentation changes the objective being optimized: its stochastic gradient is an unbiased gradient of the averaged loss.

```quote
A key observation is that the update rule (3) corresponds to SGD on an augmented empirical risk, where we take an average over all augmentations according to the measure $\mathbb{Q}$: [...] To be precise, $\nabla L(\theta,g_{i,t}X_{i})$ is an unbiased stochastic gradient for the augmented loss function [...] and hence we can view the resulting estimator as an empirical risk minimizer of $\bar{R}_{n}=n^{-1}\sum_{i=1}^{n}\bar{L}(\theta,X_{i})$.
```

> [!notation]
> - $\Phi(\theta,x)$ — the loss at parameters $\theta$ on input $x$; the source writes `L` for it.
> - $\bar\Phi(\theta,x)$ — the orbit-averaged loss for input $x$.
> - $\bar R_n$ — the empirical average of the orbit-averaged loss over $n$ training inputs.
> - $G$ — the group of transformations applied by augmentation.
> - $\mathbb{Q}$ — the distribution from which each transformation is drawn.

## Proof

[[chen2020group]], Section 3.1, Equations (3)–(5): differentiate the definition of $\bar\Phi$ under the integral and note that one draw of $g$ gives an unbiased estimator of its gradient.

## Remarks

- This is an identity about the objective and its stochastic gradient; it does not by itself say that the augmented objective has smaller estimation error.
- The statistical gain comes from the relation between the original and orbit-averaged losses, which [[chen2020group]] analyzes under invariance conditions.
- The result is stated for the group framework in the paper; the surrounding discussion also notes that some variance conclusions extend to a semigroup of transformations, while the orbit interpretation need not.