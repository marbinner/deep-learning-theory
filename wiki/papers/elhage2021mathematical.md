---
type: paper
title: "A Mathematical Framework for Transformer Circuits"
authors: [Nelson Elhage, Neel Nanda, Catherine Olsson, Tom Henighan, Nicholas Joseph, Ben Mann, Amanda Askell, Yuntao Bai, Anna Chen, Tom Conerly, Nova DasSarma, Dawn Drain, Deep Ganguli, Zac Hatfield-Dodds, Danny Hernandez, Andy Jones, Jackson Kernion, Liane Lovitt, Kamal Ndousse, Dario Amodei, Tom Brown, Jack Clark, Jared Kaplan, Sam McCandlish, Chris Olah]
year: 2021
venue: "Transformer Circuits Thread"
url: https://transformer-circuits.pub/2021/framework/index.html
arxiv: null
summary: Rewrites an attention-only transformer as a sum of paths through the residual stream, splits each head into a query-key and an output-value circuit, and reads induction heads off the weights.
review: draft
---

## What it shows

- Writes the residual stream as the sum of the token embedding and the outputs of every earlier attention head, so that a head's output is one additive term and any two layers are connected by a virtual weight, the product of one layer's output weights with another's input weights.
- Expands the logits of an attention-only transformer into a sum of end-to-end paths: a direct path that can only carry bigram statistics, one term per attention head, and, with two or more layers, terms in which heads compose.
- Splits an attention head's term into a query-key (QK) circuit, the matrix that gives the attention score for every pair of tokens, and an output-value (OV) circuit, the matrix that says how an attended token moves the logits.
- Reads a one-layer attention-only transformer as a bigram model together with skip-trigram models, each head adjusting the probability of sequences of the form "A... B C", and reports the largest entries of the expanded QK and OV matrices of its models as examples.
- Classifies the composition of attention heads into query, key and value composition, and expands the second layer's QK circuits into paths through first-layer heads.
- Identifies induction heads in a two-layer attention-only model, argues that the minimal construction uses key composition with a previous token head, and checks the account against the eigenvalues of the QK and OV matrices and against ablations of the virtual attention-head terms.

The article has no arXiv identifier or DOI: the note is verified by its URL, and `arxiv` is null.

## Limits

The framework is developed for attention-only, decoder-only transformers with no biases and no layer normalization, for models of two layers or less; the article says that MLP layers, which make up most of the parameters of a standard transformer, are the part it understands least. The analysis of the two-layer model is a case study of one model, and the article reports a correction to its attention-head composition diagram after publication.