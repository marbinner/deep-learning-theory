---
type: paper
title: "A Formal Framework for Understanding Length Generalization in Transformers"
authors: [Xinting Huang, Andy Yang, Satwik Bhattamishra, Yash Sarrof, Andreas Krebs, Hattie Zhou, Preetum Nakkiran, Michael Hahn]
year: 2025
venue: "International Conference on Learning Representations (ICLR) 2025"
arxiv: "2410.02140"
summary: Proves that an idealized learner fitting causal transformers exactly on short inputs with a minimal regularizer length-generalizes exactly on what a periodic and local Limit Transformer expresses.
review: draft
---

## What it shows

- It defines the Limit Transformer: a transformer that runs at every input length with one set of parameters at finite precision, whose attention logits may add a function of the two positions. Two properties, Periodic and Local, restrict how it uses positions (its Definitions 2 and 3).
- An idealized inference procedure chooses, for each context length, a causal transformer that matches the target on all inputs up to half that length and nearly minimizes a norm-based regularizer. This procedure ends up length-generalizing on a target exactly when the target is expressible by a Limit Transformer that is Periodic and Local (its Theorem 7).
- Every program of the language C-RASP with periodic and local positional relations translates into such a Limit Transformer (its Theorem 9). So the procedure length-generalizes on, among others, MAJORITY, DYCK-1 and the language of the strings that are some number of `a`, then as many `b`, then as many `c`, even without positional encodings (its Theorem 10).
- A periodic and local Limit Transformer has logarithmic communication complexity (its Theorem 12). So copying arbitrary strings and adding numbers of many digits are not expressible by one (its Corollary 13), and the procedure gives no length generalization on them.
- Experiments on algorithmic tasks and formal languages, with transformers trained by AdamW on inputs up to length 50 and tested up to 150, find that whether a C-RASP program exists predicts which tasks they length-generalize on (its Section 5).
- The source reads its results as a formalization of the RASP-L conjecture of [[zhou2023what]] (its Section 6).

## Limits

The guarantee is for the idealized procedure: exact fit on every input up to a length that grows without bound, and a regularizer that standard training does not use. It is not a result about gradient descent. The source does not show that the class of functions it characterizes is everything on which trained transformers length-generalize.
