---
type: paper
title: "Towards Understanding the Condensation of Neural Networks at Initial Training"
authors: ["Hanxu Zhou", "Qixuan Zhou", "Tao Luo", "Yaoyu Zhang", "Zhi-Qin John Xu"]
year: 2022
venue: "Advances in Neural Information Processing Systems 35 (NeurIPS 2022)"
arxiv: "2105.11686"
doi: "10.52202/068431-0159"
summary: Empirical and theoretical account of how small initialization drives hidden weights to condense onto isolated orientations, with the maximal number of condensed orientations tied to the multiplicity of the activation function.
review: draft
---

## What it shows

- Defines the **multiplicity** $\mu$ of an activation function $\varphi$ at the origin as the order of the first non-vanishing derivative: $\varphi^{(s)}(0)=0$ for $s=1,\dots,\mu-1$ and $\varphi^{(\mu)}(0)\neq 0$ (Definition 1). The logistic function, $\tanh$ and softplus have $\mu=1$; $x\tanh(x)$ has $\mu=2$. The rectified linear unit is not covered by Definition 1, being not differentiable at the origin, and the source keeps "multiplicity one" and "ReLU-like" as separate classes.
- **Condensation** is defined through the gradient flow of the weight $w$ of one unit: the orientation $u=w/\lVert w\rVert$ stops changing when $\dot u=0$, that is when $\mathcal{P}w:=\dot w-u(\dot w\cdot u)=0$ (Eq. 9). Under small initialization the orientation turns much faster than the amplitude (Remark 1), so weights are drawn to a few stable directions.
- **Proposition 1** (proved): under the source's Assumption 1 (the pre-activation $W^{(k)}_j x^{(k-1)}$ of every unit of every layer is $o(1)$) and Assumption 2 (the Taylor expansion holds), for the leading-order Taylor expansion of Eq. 9 as the initialization goes to zero, if either $\mu=1$ or the input of the layer is one-dimensional, the maximal number of roots of Eq. 9 is twice the multiplicity of the activation function.
- **Empirical finding** (the source's conjecture, not proved in general): across many networks and activations, the maximal number of condensed orientations in the initial training stage is twice the multiplicity of the activation function; the data affect how many orientations are reached but not this maximum (Sections 4 and 6, Appendix A.7).

> [!notation]
> - $\mu$ — the multiplicity of the activation function: the order of its first non-vanishing derivative at the origin, written `p` in the source.
> - $s$ — the order of a derivative of the activation, an index from $1$ to $\mu$.
> - $u$ — the orientation of a weight: the unit vector $u = w/\lVert w\rVert$.
> - $\mathcal{P}$ — the operator that removes the component of a vector along its own direction: $\mathcal{P}w = \dot w - u(\dot w \cdot u)$.

## Limits

- The proof covers only $\mu=1$ with arbitrary-dimensional input, or a one-dimensional layer input with arbitrary $\mu$; the general case is left as a conjecture supported by experiments (Section 5).
- The result is at the **initial training stage**, defined as the period over which the leading-order Taylor expansion stays valid, not over the whole run (Section 3).
- It is for fully connected networks and a ResNet-18-like convolutional network trained by gradient flow with a small initialization; the experiments use Adam with a small learning rate to stay near gradient flow, on two-layer, six-layer residual and convolutional networks (Sections 3, 4.1).