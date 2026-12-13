---
type: result
summary: "Trained by Adam from a small initialization on four inputs at the corners of a regular tetrahedron, a two-layer network with the activation x² tanh x, of multiplicity three, condenses onto eight orientations, more than twice six."
rigor: empirical
provenance: original
author: "Claude Opus 5.5 (claude-opus-5-5)"
date: "2026-12-13"
experiment: condensation-orientations
assumes: ["[[Small initialization of the weights]]", "[[Full-batch training]]", "[[Squared loss]]"]
contradicts: ["[[Maximal number of condensed orientations is twice the multiplicity of the activation]]"]
shows: ["[[Condensation of hidden weights]]"]
uses: ["[[Multiplicity of an activation function]]", "[[Condensation of hidden weights]]", "[[Adam]]"]
architectures: ["[[Multilayer perceptron]]"]
about: ["[[Neuron alignment and condensation]]"]
review: draft
---

A [[Two-layer network (definition)|network with one hidden layer]] of $200$ units without biases, $f(x) = \sum_{j} a_j \varphi(w_j \cdot x)$ with the activation $\varphi(z) = z^2\tanh z$, of [[Multiplicity of an activation function|multiplicity]] three, is trained on the [[Squared loss|squared loss]] by [[Adam]] on the whole training set, from an initialization in which every weight has standard deviation $0.001$. The training set is the four corners $(1,1,1)$, $(1,-1,-1)$, $(-1,1,-1)$, $(-1,-1,1)$ of a regular tetrahedron, divided by $\sqrt 3$, each with the label $1$. At the end of the initial stage, when an output first reaches $0.1$, the input weights of the units have [[Condensation of hidden weights|condensed]] onto **eight orientations**, the four corners and their opposites, each reached by at least 2 per cent of the units, and at least 95 per cent of the units lie within cosine $0.99$ of one of the eight. This holds for each of three draws of the initialization. Twice the multiplicity is six. These are the eight orientations that [[At leading order an activation of multiplicity three or more can condense onto more than twice its multiplicity orientations]] predicts for this training set at leading order.

> [!notation]
> - $a_j$ — the output weight of hidden unit $j$.
> - $z$ — the argument of the activation, a real number.

## Method

The experiment `condensation-orientations` trains the network three times, with the seeds 7, 1 and 2 of the random draws. Every output weight and every entry of every input weight is drawn from a normal distribution of mean $0$ and standard deviation $0.001$. The loss is half the mean of the squared residuals over the four examples. Adam uses the learning rate $10^{-5}$, the decay rates $0.9$ and $0.999$ of its two moments, corrected for their bias, and adds $10^{-15}$ to the root of the second moment. Training stops when the output at some input first reaches $0.1$ in absolute value, the end of the initial stage. Each unit's orientation is then $w_j / \lVert w_j \rVert$. The units are taken in order, and each joins the first group whose first unit has an orientation with cosine at least $0.99$ with its own, or else starts a group; an orientation is reached if its group holds at least 2 per cent of the units. The groups are compared with the corners and their opposites, and the share of the units within cosine $0.99$ of one of them is measured. The findings are what each run must give: eight orientations reached, and at least 95 per cent of the units near the eight.

## Remarks

- The network is trained by Adam because the source trains its networks by Adam ([[zhou2021condensation]], Section 4.1). The leading-order statement is about gradient flow; that Adam reaches the same eight orientations is what the experiment adds. A reason to expect it: Adam's step in a parameter has about the size of its learning rate whatever the size of the gradient, with the sign of the gradient, and near a corner of the tetrahedron, or its opposite, the step of a unit's input weight has the signs of that orientation, so it does not turn the weight away from it.
- The training set is symmetric: the changes of sign of two entries exchange the four corners and leave the labels as they are, and a corner and its opposite are exchanged with the sign of the output weight. The experiment checks only that each of the eight orientations is reached by at least 2 per cent of the units, not that they are reached equally often.
- The experiment tests one training set of item 2 of the leading-order statement; it says nothing about which data distributions produce more than $2\mu$ orientations.

> [!notation]
> - $\mu$ — the multiplicity of the activation function: the order of its first non-vanishing derivative at the origin.
