---
type: definition
kind: procedure
summary: A penalty on the squared norm of the discriminator's input gradient, with no target value, evaluated on the data or generator distribution.
axis: objective
source: "[[mescheder2018which]]"
locator: "Section 4.1, Equations (9) and (10)"
review: draft
---

A **zero-centered gradient penalty** is a regularizer added to the discriminator's objective that penalizes the squared norm of the discriminator's gradient with respect to its input, without aiming at a prescribed norm. The source considers two simplified versions, one averaged over the data distribution and one over the current generator distribution:

$$R_1(u)=\frac{\gamma}{2}\,\mathbb{E}_{x\sim\mathcal{D}}\bigl[\lVert\nabla_x D_u(x)\rVert^2\bigr], \qquad R_2(v,u)=\frac{\gamma}{2}\,\mathbb{E}_{x\sim\mathcal{Q}_v}\bigl[\lVert\nabla_x D_u(x)\rVert^2\bigr],$$

where $\gamma>0$ is the penalty coefficient, $u$ and $v$ are the discriminator's and generator's parameters, $\mathcal{D}$ is the data distribution and $\mathcal{Q}_v$ is the generator's distribution. The penalized discriminator update subtracts $\nabla_u R$ from the discriminator's ascent step. On the [[Dirac-GAN]], both reduce to $R(\psi)=\frac{\gamma}{2}\psi^2$.

```quote
This leads to the following regularization term:

$$R_{1}(\psi):=\frac{\gamma}{2}\E_{p_{\mathcal{D}}(x)}\left[\|\nabla D_{\psi}(x)\|^{2}\right].$$

(9)

Note that this regularizer is a simplified version of to the regularizer derived by Roth et al. (2017).
However, our regularizer does not contain the additional weighting terms and penalizes the discriminator gradients only on the true data distribution.

We also consider a similar regularization term given by

$$R_{2}(\theta,\psi):=\frac{\gamma}{2}\E_{p_{\theta}(x)}\left[\|\nabla D_{\psi}(x)\|^{2}\right]$$

(10)

where we penalize the discriminator gradients on the current generator distribution
instead of the true data distribution.
```

> [!notation]
> - $R_1$, $R_2$ — the two zero-centered gradient penalties, averaged over the data and generator distributions.
> - $\gamma$ — the positive coefficient of the penalty.
> - $u$ — the discriminator's parameters; the source writes them `\psi`.
> - $v$ — the generator's parameters; the source writes them `\theta`.
> - $\mathcal{Q}$ — the distribution of the generator's samples; the source writes it `p_{\theta}`.

## Remarks

- The penalties are *zero-centered*: unlike the [[Gradient penalty]] of WGAN-GP, they do not push the gradient norm toward one. The source motivates them as a local approximation of instance noise and attributes them to Roth et al. (2017).
- The source writes the general discriminator parameters as `\psi` and the generator parameters as `\theta`; this note writes $u$ and $v$, following [[Two time-scale update rule]] and reserving $\theta$ for all parameters.
- On the Dirac-GAN, $D_\psi(x)=\psi x$ has input gradient $\psi$, so each expectation is $\psi^2$ and both penalties equal $\frac{\gamma}{2}\psi^2$ (Section 3.3, Eq. (7)).
