---
type: paper
title: "$\\mu$pscaling small models: Principled warm starts and hyperparameter transfer"
authors: [Yuxin Ma, Nan Chen, Mateo Díaz, Soufiane Hayou, Dmitriy Kunisky, Soledad Villar]
year: 2026
venue: "International Conference on Machine Learning (ICML 2026)"
arxiv: "2602.10545"
summary: "Copies the units of a small network and rescales the hyperparameters so that the larger network has the same predictions in the whole training, for SGD, Adam and other rules that treat every weight by itself."
review: draft
---

## What it shows

- **Copies stay copies** (Proposition 2.4). In a fully connected network every unit of layer $\ell$ is replaced by $\kappa_\ell$ copies, and the weights from the copies are divided by their number. The rule changes each weight by a function of its own gradients, and this function is homogeneous of a degree $\nu$ in the gradients and the small constant together. If learning rates, weight decay and small constant are rescaled by given powers of the $\kappa_\ell$, both networks have the same predictions at every step. SGD has the degree $1$ and Adam the degree $0$.
- **Other architectures** (Theorem C.5). The same is true for networks that are written as programs with matrix products and functions of single units, if the forward pass does not use a matrix and its transpose together and the output is a mean over the last units.
- **With noise.** The method that the paper proposes adds a random perturbation to the copies, so that they can become different. The paper extends the theory of the maximal update parametrization to this start, and uses it to tune hyperparameters on small networks.

## Limits

- The exact statement leads from a narrow network to a wide one whose units are copies. A wide network with a general start is not of this form.
- What is said here was read in version 2 on arXiv, of July 2026: the abstract, Section 2 and the statement of Theorem C.5. The proofs, the theory for the perturbed start and the experiments were not read for this note.

> [!notation]
> - $\kappa_\ell$ — the number of copies of each unit of layer $\ell$; the paper writes `k`.
> - $\nu$ — the degree of the function in the rule; the paper writes `m`.
