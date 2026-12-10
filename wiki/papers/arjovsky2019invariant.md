---
type: paper
title: "Invariant Risk Minimization"
authors: [Martin Arjovsky, Léon Bottou, Ishaan Gulrajani, David Lopez-Paz]
year: 2019
venue: "arXiv preprint (the version on arXiv is the one read)"
arxiv: "1907.02893"
summary: "Invariant risk minimization seeks a representation whose optimal classifier is the same in every training environment; under linear general position it recovers the invariant predictor and fixes Colored MNIST."
review: draft
---

## What it shows

- Defines the invariant predictor of Definition 3: a representation on which one classifier is simultaneously optimal in all environments, and phrases invariance as the requirement that the conditional expectation of the label given the representation does not vary across environments. See [[Invariant predictor (definition)]].
- Shows with a structural-equation example that empirical risk minimization, robust learning over training environments and domain adaptation all fail to find the invariant predictor, and proposes the IRM objective as the paradigm that does.
- Proves (Theorem 9) that if at least $d - r + d/r$ training environments lie in linear general position of degree $r$, then a rank-$r$ representation eliciting an invariant predictor across the training environments elicits one across all environments. See [[A representation invariant across enough training environments is invariant across all environments]].
- Reports on Colored MNIST that a network trained with empirical risk minimization reaches 87.4% accuracy in the training environments and 17.1% in the test environment, where the colour correlation is reversed, while the invariant-risk-minimization-trained network reaches 70.8% and 66.9%. See [[Invariant risk minimization fixes the Colored MNIST shortcut]].
- Argues that invariance across environments is a statistical criterion for causal structure, and that the invariant predictor is the causal one.

## Limits

The theory is stated for linear predictors and a setting in which the label is a linear function of one latent variable plus centred noise independent of it, with the observable inputs a linear scrambling of that variable and one spurious one; the nonlinear case is left to future work (Section 4.2). The theorem's requirement on the number of training environments scales with the dimension of the representation, and the paper itself calls it pessimistic. The experiments are two synthetic tasks, MNIST-derived and a structural-equation model, not natural data; the Colored MNIST task is constructed so that the colour is spurious by design.

> [!notation]
> - $r$ — the rank of the representation of Theorem 9 and the degree of the linear general position of its environments.