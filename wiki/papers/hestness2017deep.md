---
type: paper
title: "Deep learning scaling is predictable, empirically"
authors: [Joel Hestness, Sharan Narang, Newsha Ardalani, Gregory Diamos, Heewoo Jun, Hassan Kianinejad, Md. Mostofa Ali Patwary, Yang Yang, Yanqi Zhou]
year: 2017
venue: "arXiv preprint"
arxiv: "1712.00409"
summary: Measures learning curves in four application domains and finds power laws in data size whose exponent a change of architecture or optimizer does not move.
review: draft
---

## What it shows

- In four domains, the validation error of state-of-the-art models falls as a power law in the size of the training set over the two to three orders of magnitude that the data can be sharded across.
- The exponents are much smaller in magnitude than the `-0.5` or `-1` of earlier theory: about `-0.128` for neural machine translation, `-0.066` for word language models, `-0.094` for character language models, `-0.35` for the cross-entropy of a ResNet on ImageNet and `-0.299` for speech recognition.
- Within a domain, changing the architecture or the optimizer shifts the curve down or up but leaves its exponent unchanged: LSTM and recurrent highway network word models have the same exponent, and so do the two speech architectures.
- The model size that best fits each shard grows sublinearly with the data, with an exponent between `0.57` and `0.92` depending on the domain.
- The paper sketches three regions of a learning curve: a small-data region where the model does no better than guessing, a power-law region, and an irreducible-error region.

## Limits

- The curves are fits to validation loss, not theorems, and the paper says the exponents are "yet to be explained by theoretical work" and "probably dependent on aspects of the problem domain or data distribution".
- The measurements are of the best model found by a hyperparameter search on each shard, so they describe the best achievable fit rather than the behaviour of one fixed model.
- Weight decay and other regularization were removed to let models overfit, so the exponents are those of underregularized training.
