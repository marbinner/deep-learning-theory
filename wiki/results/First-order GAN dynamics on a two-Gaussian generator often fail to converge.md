---
type: result
summary: In the equal-weight two-Gaussian GMM-GAN, simultaneous first-order updates and unrolled updates often fail to converge, through mode collapse, oscillation or discriminator collapse.
rigor: empirical
provenance: published
source: "[[li2018limitations]]"
locator: "Sections 5 and 6, Figures 1 and 2"
assumes: ["[[Generative adversarial network (definition)]]", "[[Two equal-weight unit-variance Gaussian modes]]", "[[GMM-GAN grid experiments and total variation criterion]]", "[[First-order and five-step unrolled updates on the GMM-GAN grid]]"]
about: ["[[Generative adversarial networks]]", "[[Mode loss during adversarial training]]"]
architectures: ["[[Generative adversarial networks]]"]
unreported: [target, regime]
review: draft
---

In the GMM-GAN with [[Two equal-weight unit-variance Gaussian modes|two equal-weight unit-variance Gaussian modes]] and data means $(-0.5,0.5)$, [[li2018limitations]] runs simultaneous first-order updates and unrolled discriminator updates over a grid of initial generator means and random initial discriminator intervals. It reports that both methods often fail to converge, with the probability of converging to total variation distance below $0.1$ much lower than for the optimal-discriminator dynamics; the failures include mode collapse, oscillation, vanishing gradients and discriminator collapse, where a discriminator interval shrinks to zero and then contributes no generator gradient (Sections 4–6). When both initial generator means are equal, all methods fail because the generator starts mode-collapsed.

```quote
We see that all three methods fail when we initialize the two generator means to be the same.
This makes sense, since in that regime, the generator starts out mode collapsed and it is impossible for it to un-“mode collapse”, so it cannot fit the true distribution well.
Ignoring this pathology, we see that the optimal discriminator otherwise always converges to the ground truth, as our theory predicts.
On the other hand, both regular first order dynamics and unrolled dynamics often times fail, although unrolled dynamics do succeed more often than regular first order dynamics.
This suggests that the pathologies in Figure 1 are not so rare, and that these first order methods are quite often unable to emulate optimal discriminator dynamics.
```

## Method

The source sets the data means to $(-0.5,0.5)$, varies each initial generator mean over a grid from $-1$ to $1$, draws random initial discriminator intervals, repeats 120 times at each grid point, and runs 3000 iterations with constant step size $0.3$. Convergence is declared when total variation distance to the data distribution is below $0.1$ (Section 5).

## Remarks

- The finding is empirical and concerns the source's GMM-GAN, in which the two data modes have equal weight; it does not isolate a low-probability mode.
- Because the generator's two means are two parameters of one mixture, moving one mean affects the generated distribution as a whole, but the source does not formulate a shared-parameter competition condition between modes.
- The source says it does not prove convergence for first-order dynamics because the simulations show they do not converge (Section 4).
