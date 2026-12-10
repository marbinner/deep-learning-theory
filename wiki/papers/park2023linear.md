---
type: paper
title: "The Linear Representation Hypothesis and the Geometry of Large Language Models"
authors: [Kiho Park, Yo Joong Choe, Victor Veitch]
year: 2024
venue: "Proceedings of the 41st International Conference on Machine Learning (ICML), 2024"
arxiv: "2311.03658"
summary: Formalises linear representations of concepts in the embedding and unembedding spaces of a language model, proves they correspond to probing and steering, and defines a causal inner product that unifies them.
review: draft
---

## What it shows

- Defines a concept as a latent variable caused by the context and causing the output, and an unembedding representation of a concept as a direction in which every counterfactual difference of word vectors lies.
- Proves that an unembedding representation is the direction of a logistic regression that predicts the concept from the context, given that the output is one of the counterfactual pair.
- Defines an embedding representation of a concept from pairs of contexts that move only the target concept, and proves that adding it to a context changes that concept in the output distribution and leaves causally separable concepts unchanged.
- Defines a causal inner product as one under which causally separable concepts are orthogonal, and proves that it maps each unembedding representation to the embedding representation of the same concept.
- Shows, in its main experiments on LLaMA-2 7B with 27 concepts, that counterfactual pairs point to a common direction for all but one of them (the exception is the concept thing to part), that the estimated causal inner product makes most pairs of concepts nearly orthogonal, and that the resulting directions act as probes and as steering vectors; Section D.2 repeats the inner-product comparison on Gemma-2B.

## Limits

The formal results are about a language model whose next-word distribution is a softmax of an inner product of a context vector and a word vector. The main experiments are on LLaMA-2 7B, on 27 concepts built from word pairs and translations; Section D.2 also compares the two inner products on Gemma-2B. The paper does not address the parameters of the model or the activations of its intermediate layers, and it says that extending the causal inner product there is left for future work. The paper states that the inner product is identified only up to a diagonal matrix, and it fixes that matrix to the identity without a principle for choosing it.
