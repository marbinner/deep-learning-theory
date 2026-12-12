---
type: paper
title: "Optimal Approximation and Learning Rates for Deep Convolutional Neural Networks"
authors: [Shao-Bo Lin]
year: 2023
arxiv: "2308.03259"
summary: "Zero-padded convnets with max pooling approximate smooth targets on the cube at rate depth squared over log depth to the minus two smoothness over the dimension, optimal up to logs; ERM over the class is minimax up to logs."
review: draft
---

> [!notation]
> - $s$ — the filter size of the convolutional layers, and, as the source's index of smoothness writes it in the exponent of the rate, the smoothness index of the target class; the two share the letter in the source's text.
> - $r$ — the smoothness index of the target class: the integer order of differentiability of the target, with the derivatives of that order Hölder continuous.
> - $c_0$ — the constant of the Hölder condition on the derivatives of order $r$: the source writes the smoothness as $r = s + \mu$ with the Hölder exponent $\mu$; this wiki writes the index $r$ and keeps the constant $c_0$.
> - $C_1$, $C_2$, $C_3$ — the constants of the source's bounds, depending only on the smoothness, the Hölder constant, the filter size and the dimension.
> - $M$ — the bound on the labels $|y_i| \le M$, and the level at which the target class is truncated; the source uses the same letter for both.
> - $N$ — the number of parameters of a network, used for the shallow comparison.
> - $\delta$ — the confidence level of the learning bound: the bound holds with confidence $1 - \delta$.
> - $\mu$ — the Hölder exponent of the derivatives of order $s$ of the source's smooth class.

## What it shows

- The network (eDCNN): convolutional layers with one-side zero padding — the width grows by the filter size $s$ at every layer — ReLU activations, and max pooling at fixed layers and fixed pool sizes, so that the number of free parameters grows linearly in the depth $L$ and the width stays bounded (Section 2, equations (1.3)–(1.5), (2.2), (2.3)). Without pooling the un-padded network's width shrinks with depth and it is not a universal approximant (Section 1).
- For every target of the smooth class on the unit cube — smoothness index $r$, Hölder constant $c_0$, filter size $s \ge 2$ — the distance in the uniform norm between the truncated target class and the truncated network class is squeezed between $C_1 (L\log L)^{-2r/d}$ and $C_2 (L/\log L)^{-2r/d}$, so the rate is optimal up to a logarithmic factor (Theorem 2.1). The constants depend only on $r$, $c_0$, $s$ and $d$.
- The same reading of the network as depth: with $L$ layers there are $O(L)$ free parameters, and the rate $(L^2/\log L)^{-r/d}$ in the number of parameters beats the rate $N^{-r/d}$ of shallow networks and the rate $L^{-r/d}$ stated earlier for zero-padded convolutional networks (Section 2).
- Learning: under $|y_i| \le M$, a target in the same smooth class and i.i.d. samples, empirical risk minimization over the truncated class with the depth chosen of order $m^{d/(4r+2d)}$ reaches excess risk $C_3 m^{-2r/(2r+d)}(\log m)^{\max\{2r/d,\,2\}}$ with confidence $1-\delta$ (Theorem 3.1), and the minimax lower bound of the classical theory says no algorithm does essentially better on the class (Corollary 3.2 and its discussion).

## Limits

- The theorems are about approximation on the cube and about least squares empirical risk minimization over the fixed architecture; the paper says nothing about training algorithms finding the weights, and the rate is for the depth as the only parameter, with fully connected layers excluded on purpose (Section 3).
- The approximation theorem needs $s \ge 2$ and smoothness $r > 0$ with the $s$-th derivatives Lipschitz of exponent $\mu \le 1$ (equation (2.4)); the learning theorem needs bounded labels and an i.i.d. sample.
- The upper and lower bounds of Theorem 2.1 differ by one power of $\log L$; the paper calls the rate optimal "up to a logarithmic factor" and does not settle the gap.
- The paper is an arXiv preprint; the version read is of August 2023.
