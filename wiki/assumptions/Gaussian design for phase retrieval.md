---
type: assumption
aliases: [Gaussian inputs in phase retrieval, Gaussian design]
summary: The training inputs of the phase retrieval problem are independent draws from the standard normal distribution, $x_i \sim \mathcal{N}(0, I_d)$.
axis: data
source: "[[wang2021quickly]]"
locator: "Section 3.1"
review: draft
---

The training inputs of the phase retrieval problem are independent draws from the standard normal distribution in $d$ dimensions,

$$x_i \sim \mathcal{N}(0, I_d),$$

and the source takes them as known before training. The labels are $y_i = (x_i^\top \theta_\star)^2$ for a unit vector $\theta_\star$, and the task is to recover $\theta_\star$ up to its sign.

```quote
Following the works of Candés et al. (2013); Chen et al. (2018), [...] we assume that the design vectors $\{x_{i}\}$ (which are known a priori) are from Gaussian distribution $x_{i}\sim N(0,I_{d})$.
```

## Remarks

- The condition is the data half of the phase retrieval setting of [[wang2021quickly]], which recovers $\theta_\star$ up to sign from the measurements $y_i = (x_i^\top \theta_\star)^2$. The source writes the signal `w_\star`; the wiki writes $\theta_\star$. The wiki has no page for that problem yet; the assumption states the data condition on its own, and the labels follow from the source's problem (1).
- [[Isotropic Gaussian covariates]] states the same distribution for the inputs of a regression problem; this note is the condition as [[wang2021quickly]] states it for phase retrieval, with the inputs known before training.
- The source writes the design vectors `x_i` and the distribution `N(0, I_d)`; this note writes the same distribution with the wiki's `\mathcal{N}`.
