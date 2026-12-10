---
type: paper
title: "AtP*: An efficient and scalable method for localizing LLM behaviour to components"
authors: [János Kramár, Tom Lieberum, Rohin Shah, Neel Nanda]
year: 2024
arxiv: "2403.00745"
summary: Studies attribution patching as a fast approximation to activation patching, identifies two classes of false negatives, and proposes AtP*, which finds important components at lower cost in Pythia models up to 12B parameters.
review: draft
---

## What it shows

- Defines the contribution of a node as the absolute expected change in a metric when the node's activation on a clean prompt is replaced by its value on a reference prompt, and notes that computing it exactly needs one forward pass per node.
- Studies **attribution patching** (AtP), the first-order Taylor approximation of that change, which scores every node with two forward passes and one backward pass.
- Identifies two failure modes that produce false negatives: attention queries and keys whose local gradient does not reflect a saturated softmax, and cancellation between direct and indirect effects when their sum is small.
- Proposes **AtP***, which recomputes the attention softmax for query and key nodes and takes a linear approximation after it, and adds **GradDrop**, which zeroes the gradient of a layer's contribution to the residual stream and averages the resulting estimates over layers.
- Finds that AtP outperforms the alternative approximate methods it compares with, and that AtP* improves on AtP, on the cost of verified recall of the most important nodes in Pythia models from 410M to 12B parameters.
- Provides a diagnostic that uses subset sampling to put an upper confidence bound on the size of the largest effect that AtP* may have missed.

## Limits

The experiments use a few prompt pairs and prompt distributions, and the ground truth is activation patching with the absolute expected effect. MLP neurons are not a semantically meaningful unit. The method localizes behaviour to nodes, not to edges of a circuit. AtP* pays an upfront cost and can be worse than AtP when it finds no additional false negatives.
