---
type: paper
title: "Scaling data-constrained language models"
authors: [Niklas Muennighoff, Alexander M. Rush, Boaz Barak, Teven Le Scao, Aleksandra Piktus, Nouamane Tazi, Sampo Pyysalo, Thomas Wolf, Colin Raffel]
year: 2023
venue: "Advances in Neural Information Processing Systems 36 (NeurIPS 2023)"
arxiv: "2305.16264"
doi: 10.52202/075280-2191
summary: Trains more than 400 language models on repeated data and fits a scaling law in which repeated tokens and excess parameters are worth less than fresh ones.
review: draft
---

## What it shows

- The paper trains transformer language models with the GPT-2 architecture and tokenizer, from 10 million to 9 billion parameters, for up to 900 billion total tokens and up to 1500 epochs, on subsets of C4, and reports loss on a held-out test set rather than on the training data.
- In the data-constrained regime the loss is fitted by an extension of the Chinchilla law in which the number of training tokens and the number of parameters are replaced by effective quantities that saturate as the data is repeated or the model is enlarged beyond what the data can support.
- The fitted half-lives are about 15.4 repetitions of the data and 5.3 repetitions of the parameters, so excess parameters lose their value faster than repeated tokens; the fit on 182 runs has an $R^2$ of 0.77 against 0.45 for the Chinchilla form applied unchanged.
- With a fixed compute budget, training for up to 4 epochs of repeated data changes the loss negligibly: the 8.7-billion-parameter model trained for four epochs finishes 0.5 per cent above the single-epoch model, and downstream performance differs insignificantly up to about four epochs.
- Repeating further continues to help, but the returns decay to zero: the paper finds meaningful gains up to about 16 epochs.
- The data-constrained efficient frontier allocates additional compute to more epochs rather than to more parameters, in contrast to the equal scaling of parameters and data that [[hoffmann2022training]] find for unique data. A 9.3e21-FLOP model trained on 25 billion unique tokens with 27 per cent fewer parameters than the Chinchilla allocation has better loss and downstream performance.
- Mixing Python code into the training data gives an effective doubling of the tokens for natural-language tasks; of the two filtering steps it tests, perplexity filtering is effective and deduplication does not improve downstream performance on C4, and filtering is more effective on a noisier corpus.

## Limits

- The fit is empirical, over one dataset (C4), one architecture family and one tokenizer, and the coefficients are specific to them; the paper fits the exponents on C4 from runs of [[hoffmann2022training]].
- The functional form assumes that excess parameters and excess epochs can only plateau the loss and never raise it, and the outliers in which they do raise it are removed from the fit, though the paper says it cannot identify all such runs. The paper reports that excess parameters do hurt in its own experiments and attributes this to hyperparameters, in particular to the absence of explicit regularization.
- The paper reports epoch-wise double descent in its own runs, where the loss rises around 200 epochs and then falls again, and says that this contributes noise to the fit.
- The paper repeats the entire available corpus rather than a fraction of it, and says that repeating a fraction may need an additional parameter for the repeated fraction and for when in training the repetition occurs.
