---
type: paper
title: "Towards Understanding Grokking: An Effective Theory of Representation Learning"
authors: [Ziming Liu, Ouail Kitouni, Niklas Nolte, Eric J. Michaud, Max Tegmark, Mike Williams]
year: 2022
venue: NeurIPS 2022
arxiv: "2205.10343"
summary: Attributes generalization on modular arithmetic to structured input embeddings, and maps the regimes of learning into comprehension, grokking, memorization and confusion.
review: draft
---

## What it shows

- Studies grokking in a toy model that maps two symbols through trainable embeddings and a decoder, and in a transformer on modular addition.
- Defines a measure of how much structure the learned embeddings have, and reports [[Structured representations predict generalisation on addition]]: the accuracy predicted from the embeddings alone matches the accuracy of the whole model.
- Builds a heuristic effective theory of the embedding dynamics, whose predicted critical training fraction and time to generalize agree qualitatively with the toy model.
- Reports [[Four phases of learning]]: a grid over the decoder learning rate and weight decay separates comprehension, grokking, memorization and confusion, with grokking in a band between comprehension and memorization.
- Induces grokking on MNIST by reducing the training set to one thousand examples and increasing the scale of the initialization, and finds the same four phases there.

## Limits

The effective theory is a heuristic model of the embedding dynamics, and its predictions agree only qualitatively with the trained networks. The measure of representation quality is defined for the addition task and checked with one-dimensional embeddings; it does not by itself explain why the structure forms when it does.
