---
type: result
summary: In a one-hidden-layer globally gated deep linear network, the order parameter matrix U_1 of kernel shape renormalization equals the posterior average of the readout-weight Gram matrix across gating branches, normalized by the hidden width.
rigor: heuristic
provenance: published
source: "[[li2022globally]]"
locator: "Section 3, Eq. (7); Appendix A.1"
assumes: ["[[Gated deep linear network (definition)]]", "[[Gaussian prior on the weights]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Samples proportional to the hidden width]]"]
independent-of: ["data", "target", "algorithm"]
shows: []
quantity: []
models: ["[[Gated deep linear network]]"]
architectures: []
review: draft
---

Take a [[Gated deep linear network (definition)|gated deep linear network]] of depth $2$ with one hidden layer of width $m$, input dimension $d$, $M$ gating units and one scalar output, with [[Gaussian prior on the weights|Gaussian prior]] variance $\sigma_w^2$, under the [[Gaussian likelihood with an inverse temperature|Gaussian likelihood]] at inverse temperature $\beta$ in the zero-temperature limit $\beta\to\infty$, and in the finite-width thermodynamic limit of [[Samples proportional to the hidden width]] ($n,m\to\infty$ with $n/m$ fixed positive and $M$ fixed). Let $a_{k,i}$ be the readout weight from dendritic branch $k$ of hidden unit $i$ to the output, and let the angle brackets denote the average over the posterior distribution of all parameters of the network. Then the $M\times M$ order parameter matrix $U_1$ of the [[Renormalized kernel of a globally gated deep linear network|renormalized kernel]] satisfies

$$(U_1)_{kk'} = \left\langle \frac{1}{m}\sum_{i=1}^{m} a_{k,i} a_{k',i} \right\rangle, \qquad k,k'=1,\dots,M.$$

That is, $U_1$ is the posterior mean of the hidden-width-normalized Gram matrix of the readout weights across gating branches; its diagonal entries measure the posterior mean squared readout weight of each gating branch.

```quote
where $\circ$ denotes element-wise multiplication. In the linear
case (which corresponds to $M=1)$, the GP kernel is renormalized
by a scalar factor. In the $M>1$ case, the effect of renormalization
is more drastic as it changes that not only the amplitude but also
the shape of the kernel. The renormalization matrix has an interesting
physical interpretation that relates it to the readout weights ${\bf a}$
of GGDLNs,

$$U_{1}^{mn}=\langle\frac{1}{N}\sum_{i=1}^{N}a_{m,i}a_{n,i}\rangle$$

(7)
```

> [!notation]
> - $U_1$ — the $M\times M$ symmetric order parameter matrix of a one-hidden-layer network.
> - $a_{k,i}$ — the readout weight from dendritic branch $k$ of hidden unit $i$ to the scalar output; the source writes it `a_{m,i}`.
> - $M$ — the number of gating units of the network.

## Derivation

The source proves Eq. (7) in Appendix A.1 by calculating the posterior average of the normalized readout-weight Gram matrix entry by entry: integrating the readout weights out of the Gaussian posterior gives the identity times the prior variance minus a term quadratic in auxiliary variables, averaging over the hidden weights and over the auxiliary integration variables reduces it to a matrix inverse, and the saddle-point equation identifies that inverse with $U_1$. As with the rest of the finite-width theory, the derivation is a mean-field saddle-point calculation without a rigorous error bound and is recorded as heuristic.

## Remarks

- The source writes the gating-branch indices as `m, n` and the hidden width as `N`; here they are $k,k'$ and $m$.
- The identity relates the kernel renormalization matrix to a posterior average of the readout weights, which is why the matrix $U_1$ can amplify some gating branches over others when their receptive fields match the task (Section 4.1).
- The average is over the posterior, not over initializations or over gradient-descent solutions; in the source the identification with Langevin equilibrium and the comparison with gradient-descent readout weights are separate numerical checks (Section 3 and Appendix B.2; Figure 7).
