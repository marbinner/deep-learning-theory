---
type: paper
title: "Transformers learn in-context by gradient descent"
authors: [Johannes von Oswald, Eyvind Niklasson, Ettore Randazzo, João Sacramento, Alexander Mordvintsev, Andrey Zhmoginov, Max Vladymyrov]
year: 2023
venue: "Proceedings of the 40th International Conference on Machine Learning, PMLR 202:35151–35174"
arxiv: "2212.07677"
summary: Constructs weights for a linear self-attention layer that make it perform one gradient descent step, and shows that trained self-attention transformers match gradient descent or a curvature-corrected variant.
review: draft
---

## What it shows

- Gives an explicit construction of key, query and value matrices and a projection for a single-head linear self-attention layer such that one layer update is identical to one step of gradient descent on a mean squared error over the in-context examples.
- Shows that the construction stacks, so that each further layer performs another gradient step.
- Trains linear self-attention layers on linear regression tasks with $n = 10$ in-context examples, inputs uniform on $[-1,1]$ and teacher weights from $\mathcal{N}(0, I)$. The trained layer's predictions, sensitivities and losses agree with one gradient step; after a scalar correction the trained weights interpolate with the constructed weights without a loss increase.
- Finds that trained two-layer and five-layer self-attention models outperform plain gradient descent and align with a variant that also transforms each input by subtracting a multiple of $X X^\top x$, which the authors call GD++. They interpret the transformation as an iterative curvature correction.
- Adds an MLP before the attention layer and shows that the combination can be explained as gradient descent on a kernelized regression loss with the kernel induced by the MLP, and trains such a model on sine-wave regression.
- Trains a two-layer model on the standard alternating token construction and interprets the first layer as copying target data into the input tokens; the second layer then performs one gradient step.

## Limits

The constructions concern linear self-attention, and the authors report that softmax attention and layer normalization match gradient descent less well in their settings. The empirical part is on small regression tasks. The authors say the findings may explain only a limited part of in-context learning in large models and leave noisy data, weight regularization and logistic regression open.
