---
type: result
summary: In reported simulations of the mean-learning Wasserstein GAN, simultaneous gradient descent settles into a limit cycle around the equilibrium and the cycle persists under gradient penalty, momentum and asymmetric updates.
rigor: empirical
provenance: published
source: "[[daskalakis2018training]]"
locator: "Section 3, Figure 1, and Appendix B, Figure 5"
assumes: ["[[Mean-learning Wasserstein GAN]]", "[[Simultaneous gradient descent]]"]
unreported: [target, initialization, regime]
about: ["[[Cycles in the space of distributions]]", "[[Generative adversarial networks]]", "[[Min-max optimization]]"]
architectures: ["[[Generative adversarial networks]]"]
review: draft
---

In the [[Mean-learning Wasserstein GAN]], the source runs [[Simultaneous gradient descent]] on the expected WGAN loss $\mathcal{L}(\alpha,u)=\langle u,\mu-\alpha\rangle$ and reports that it converges to a limit cycle around the equilibrium $(\alpha,u)=(\mu,0)$ rather than to the equilibrium. The generator's distribution at parameter $\alpha$ is $\mathcal{N}(\alpha,I_d)$, so the limit cycle of $\alpha$ around $\mu$ is a cycle of the generated distribution around the data distribution $\mathcal{N}(\mu,I_d)$. The source also reports that the cycle persists, with narrower range, when gradient penalty, momentum or Nesterov momentum is added, and when the discriminator is trained multiple times per generator update; optimistic mirror descent instead reaches the equilibrium in the last iterate in the same example.

```quote
We simulated simultaneous training in this zero-sum game under the GD and under OMD dynamics and we find that GD dynamics always lead to a limit cycle irrespective of the step size or other modifications. In Figure 1 we present the behavior of the GD vs OMD dynamics in this game for $v=(3,4)$. We see that even though GD dynamics leads to a limit cycle (whose average does indeed equal to the true vector), the OMD dynamics converge to $v$ in terms of the last iterate. In Figure 2 we see that the stability of OMD even carries over to the case of Stochastic Gradients, as long as the batch size is of decent size.
```

> [!notation]
> - $\mu$ — the true mean of the data; the source writes it `v`.
> - $\alpha$ — the generator's displacement parameter; the source writes it `\theta`.
> - $u$ — the discriminator's linear parameter vector; the source writes it `w`.
> - $\gamma$ — the momentum coefficient in the appendix experiments; the source writes it `\gamma`.

## Method

The source simulates the expected dynamics of the mean-learning WGAN in dimension $d$ with data $\mathcal{N}(\mu,I_d)$, generator $z\mapsto z+\alpha$, and linear discriminator $D_u(x)=\langle u,x\rangle$ (Section 3). Figure 1 plots the trajectory for $\mu=(3,4)$ with weight clipping at $10$ on the discriminator; it reports a limit cycle for gradient descent and last-iterate convergence for optimistic mirror descent. Appendix B considers the same example with a gradient penalty of weight $\lambda=0.1$ and step size $\eta=0.1$, with momentum $\gamma=0.5$ at $\eta=0.1$, with momentum and gradient penalty (step size $0.1$, momentum $0.2$, penalty $0.1$), with momentum and gradient penalty and the generator updated once every $15$ discriminator iterations, and with Nesterov momentum and gradient penalty and the generator updated once every $15$ discriminator iterations; Figure 5 shows that the cycles persist in each variant. The source does not report the initialization of the parameters, the number of iterations, or a target distribution separate from the data mean.

## Remarks

- The quote's statement that gradient descent "always" leads to a limit cycle is a report of the source's simulations and of the linear dynamics of the example; it is not stated as a theorem for every step size and every modification in the paper. The separate theoretical result for bilinear games is [[Optimistic mirror descent converges in the last iterate on bilinear games]] and the source's Proposition 1 for gradient descent.
- In the exact expected game, the unclipped simultaneous updates of $(\alpha,u)$ around $(\mu,0)$ have a rotation matrix whose squared norm multiplies each step by $1+\eta^2$. Figure 1 applies weight-clipping at $10$ to the discriminator, so the cycle it displays is the simulated clipped dynamics, not an exact closed orbit of the unclipped linear map.
- The generator's parameter $\alpha$ and its generated distribution $\mathcal{N}(\alpha,I_d)$ are in one-to-one correspondence, so here the parameter cycle and the distribution cycle are the same phenomenon. For a network with redundant parameterizations the two can differ, which is the question of the page [[Cycles in the space of distributions]].
