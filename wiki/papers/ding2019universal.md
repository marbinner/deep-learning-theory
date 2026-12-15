---
type: paper
title: "On the Universal Approximability and Complexity Bounds of Quantized ReLU Neural Networks"
authors: [Yukun Ding, Jinglan Liu, Jinjun Xiong, Yiyu Shi]
year: 2019
venue: "International Conference on Learning Representations (ICLR) 2019"
arxiv: "1802.03646"
doi:
summary: Proves universal approximability of ReLU networks with a finite set of weight values for Sobolev targets and bounds the weights, depth and bits needed for error ε.
review: draft
---

## What it shows

- A ReLU network whose weights take at most $\Lambda$ distinct values (linear or nonlinear quantization) can approximate any function in the unit ball of the $L^\infty$ Sobolev space of order $s$ on $[0,1]^d$ to any error $\varepsilon$ (Theorem 1 for a fixed architecture, Theorem 3 for a function-dependent architecture on the interval).
- For a fixed function-independent structure with $\Lambda$ distinct weights, the constructed network has depth $O(\Lambda\log^{1/(\Lambda-1)}(1/\varepsilon)+\log(1/\varepsilon))$ and $O(\Lambda\log^{1/(\Lambda-1)+1}(1/\varepsilon)(1/\varepsilon)^{d/s})$ weights (Theorem 1); with linear quantization of step $1/\Lambda$ the number of weights is $O((\log(1/\varepsilon)+\log^2(1/\varepsilon)/\log\Lambda)(1/\varepsilon)^{d/s})$ (Theorem 2).
- For a constant number of distinct weights the number of weights needed is at most $O(\log^5(1/\varepsilon))$ times that of an unquantized network for the same error (Section 7).

> [!notation]
> - $\Lambda$ — the number of distinct weight values; the source writes it `\lambda`.
> - $s$ — the order of the $L^\infty$ Sobolev space; the source writes it `n`.
> - $\varepsilon$ — the approximation error; the source writes it `\epsilon`.

## Limits

- Only the weights are quantized to a finite set of values; the network computes with exact real arithmetic and the paper explicitly excludes quantized activations from its analysis, saying that with limited output precision the network cannot achieve arbitrary accuracy (Section 2).
- The bounds are upper bounds from explicit constructions; the paper says a matching lower bound for quantized networks is still missing (Section 7).
- The target is in a Sobolev ball with bounded weak derivatives up to order $s$; the paper does not prove a depth separation or treat smooth targets under rounded intermediate activations.
