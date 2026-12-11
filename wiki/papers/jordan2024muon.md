---
type: paper
title: "Muon: An optimizer for hidden layers in neural networks"
authors: ["Keller Jordan", "Yuchen Jin", "Vlado Boza", "Jiacheng You", "Franz Cesista", "Laker Newhouse", "Jeremy Bernstein"]
year: 2024
venue: "Keller Jordan's blog"
url: "https://kellerjordan.github.io/posts/muon/"
summary: Introduces Muon, an optimizer that replaces the momentum of the gradient of each matrix parameter by its nearest semi-orthogonal matrix through a Newton-Schulz iteration, and reports its training-speed records.
review: draft
---

## What it shows

- Defines Muon for the two-dimensional parameters of a network's hidden layers: it takes the update of SGD with momentum and applies a Newton-Schulz iteration to it, which approximately replaces the update matrix by the nearest semi-orthogonal matrix, equivalently the product of the two orthogonal factors of its singular value decomposition (the sections "Definition" and "The design of Muon").
- Gives the Newton-Schulz iteration with the coefficients 3.4445, -4.7750 and 2.0315 and five steps, which it finds enough to orthogonalize the update in bfloat16, and derives that its steps apply a quintic polynomial to the singular values of the update.
- Reports that Muon improved the CIFAR-10 training-speed record from 3.3 to 2.6 A100-seconds, improved the NanoGPT speed record by a factor of 1.35, and trained a 1.5B-parameter transformer to GPT-2 XL level on HellaSwag in 10 8xH100-hours against 13.3 for AdamW.
- Says that the public implementation makes Nesterov momentum the default, because it works a bit better than SGD momentum in every case tested, and that Muon works better when the query, key and value parameters are optimized separately.
- Says that scalar and vector parameters, and the input and output layers, should be optimized by a standard method such as AdamW.

## Limits

- The algorithm is given as a figure, and the post reports no theorem about convergence or about why orthogonalization helps; it motivates the update by a connection to Shampoo and by an observation that the updates of SGD momentum and Adam for transformer matrices have a high condition number, offered as a speculation.
- The empirical evidence is speed records on CIFAR-10 and NanoGPT and a short 1.5B-parameter run, and the post itself lists as open whether Muon scales to 20B parameters and beyond, whether the iteration can be distributed, and whether it works for finetuning and reinforcement learning.
- The post's prose states no weight decay term; [[liu2025muon]] state that the original implementation omits it.
