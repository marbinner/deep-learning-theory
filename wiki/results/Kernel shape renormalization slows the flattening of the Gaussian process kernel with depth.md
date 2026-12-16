---
type: result
summary: In a deep globally gated deep linear network in the finite-width thermodynamic limit, the source's renormalized kernel shrinks to zero with depth more slowly than the Gaussian-process kernel on odd-even MNIST.
rigor: heuristic
provenance: published
source: "[[li2022globally]]"
locator: "Section 4.2, Figure 5; Appendix C.3"
assumes: ["[[Gated deep linear network (definition)]]", "[[Gaussian prior on the weights]]", "[[Gaussian likelihood with an inverse temperature]]", "[[Samples proportional to the hidden width]]", "[[MNIST]]", "[[Odd-even MNIST task]]"]
independent-of: ["algorithm"]
shows: []
quantity: ["[[Renormalized kernel of a globally gated deep linear network]]"]
uses: ["[[Renormalized kernel of a globally gated deep linear network]]"]
models: ["[[Gated deep linear network]]"]
architectures: []
review: draft
---

Consider a [[Gated deep linear network (definition)|gated deep linear network]] of depth $L$ with $L-1$ hidden layers, width $m$, $M$ gating units and one scalar output, with a [[Gaussian prior on the weights|Gaussian prior]] of variance $\sigma_w^2$, under the [[Gaussian likelihood with an inverse temperature|Gaussian likelihood]] in the zero-temperature limit and in the finite-width thermodynamic limit of [[Samples proportional to the hidden width]]. For a network with several hidden layers the source extends the [[Renormalized kernel of a globally gated deep linear network|renormalized kernel]] by introducing one order parameter matrix per hidden layer (Appendix A.2, Eqs. (40) to (42), and Appendix A.3, Eq. (47)), giving $\tilde K_{L-1}$ for a network of depth $L$ (the source's $\tilde K_L$ for a network with $L$ hidden layers).

The normalized kernel

$$\mathcal K_{L-1}(x,y) = \frac{\tilde K_{L-1}(x,y)}{\tilde K_{L-1}(x,x)^{1/2}\tilde K_{L-1}(y,y)^{1/2}}$$

measures the cosine of the hidden representations under the kernel and lies in $[-1,1]$. As depth grows, the Gaussian-process kernel flattens: for random threshold gates with $M\to\infty$ it tends to zero for any nonzero angle between the inputs, and the source reports that the renormalized kernel of the finite-width theory shrinks to zero at a much slower rate than the Gaussian-process kernel. On odd-even MNIST classification, the source evaluates the two kernels for depths up to several layers (Figure 5(a)-(c)) and finds that the fraction of kernel elements smaller than or equal to $0.05$ grows faster for the Gaussian-process kernel than for the renormalized kernel; in that example the finite-width network with the less flattened kernel has a smaller bias contribution to the generalization error for $L>2$ (more than one hidden layer) than the Gaussian-process limit (Figure 5(d)).

```quote
We now consider the effect of the matrix renormalization on GGDLNs
with more layers. We begin by analyzing the renormalization effect on the shape of the kernel in deep architectures. It is well known
that the GP kernel of many nonlinear networks flattens (the kernel function goes to a constant) as network
depth increases [2], ultimately losing information
about the input and degrading generalization performance. Here we
show that kernel shape renormalization slows down flattening of kernels
by incorporating data relevant information into the learned weights.
[...]
In Fig.$\text{\ref{fig:Shape-renormalization-slows} },$we study the
effect of kernel renormalization on the ’flattening’ effect of deep GGDLNs.
As shown in Fig.5 (a)-(c),
the elements of the renormalized kernel shrink to zero at a much slower
rate compared to the GP kernel.
```

> [!notation]
> - $\mathcal K_{L-1}$ — the normalized renormalized kernel of a network of depth $L$, which has $L-1$ hidden layers; the source writes $\mathcal K_L$ with its $L$ counting hidden layers.
> - $\tilde K_{L-1}$ — the renormalized kernel of a network of depth $L$; the source writes $\tilde K_L$ with its $L$ counting hidden layers.
> - $M$ — the number of gating units of the network.

## Derivation

The source computes the renormalized kernel by extending the saddle-point integration of Appendix A.1 to several hidden layers: integrating out one layer at a time introduces an order parameter matrix of size $M^l\times M^l$ for layer $l=1,\dots,L-1$ of a depth-$L$ network, and the renormalized kernel is given by Eqs. (40) to (42) of Appendix A.2 and Eq. (47) of Appendix A.3. It then evaluates the distribution of kernel elements for the renormalized kernel and for the Gaussian-process kernel on the odd-even MNIST task with the parameters of Appendix C.3 (`M=6`, `N=500`, `P=600`, `P_t=2000`, `sigma=1`, using normalized and centered $784$-dimensional inputs). The comparison is numerical and the theory is the mean-field saddle-point theory, so the result is heuristic rather than proved.

## Remarks

- The source counts hidden layers with its `L`; a wiki depth-$L$ network has $L-1$ hidden layers, so the source's renormalized kernel `\tilde K_L` and normalized kernel `\mathcal K_L` are $\tilde K_{L-1}$ and $\mathcal K_{L-1}$ here.
- The source says that mitigating the flattening of the Gaussian-process kernel is a general feature of its renormalized kernel across parameters, but that the effect on generalization, and especially on the bias, can differ between parameter regimes; in the Figure 5 example it improves the bias for $L>2$ (more than one hidden layer), while Appendix Figure 6 shows a regime where the renormalized kernel mitigates flattening but has worse bias.
- The Gaussian-process flattening is analytic for the special case of random zero-threshold gates with $M\to\infty$, where the normalized kernel at wiki depth $L$ is $((\pi-\theta)/\pi)^{L-1}\cos\theta$ for angle $\theta$ between the inputs (Section 4.2).
