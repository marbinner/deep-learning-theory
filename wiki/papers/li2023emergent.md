---
type: paper
title: "Emergent World Representations: Exploring a Sequence Model Trained on a Synthetic Task"
authors: [Kenneth Li, Aspen K. Hopkins, David Bau, Fernanda Viégas, Hanspeter Pfister, Martin Wattenberg]
year: 2023
venue: ICLR 2023
arxiv: "2210.13382"
summary: Trains a GPT variant on Othello move sequences, recovers the board state from its activations with a nonlinear probe, and edits those activations to change the moves it predicts.
review: draft
---

## What it shows

- Trains an 8-layer GPT model, Othello-GPT, on sequences of legal Othello moves with no description of the rules, and reports that its top-1 move prediction is legal in all but $0.01\%$ of cases on the synthetic dataset and $5.17\%$ on championship games (Section 2.3).
- Reports that a two-layer MLP probe on the residual stream recovers the colour of each tile with error rates between $1.7\%$ and $12.8\%$ depending on the layer and dataset, while a linear probe never goes below about $20\%$ (Section 3, Tables 1 and 2).
- Intervenes on the activations by gradient descent on the probe's class score for one tile, so that the probe reports a counterfactual board state, and reports that the model then predicts moves legal in that state, with an average of $0.12$ and $0.06$ errors on natural and unnatural boards against $2.68$ and $2.59$ without intervention (Section 4).
- Uses the same intervention to draw latent saliency maps of a prediction over the board (Section 5).

## Limits

One 8-layer transformer with a 512-dimensional residual stream on Othello, and two training sets of game transcripts. The paper reports that linear probes fail on the absolute colours Black, White and Empty, which the follow-up work of [[nanda2023emergent]] changes by probing relative to the player. Probing is correlational; the paper uses the interventions as its evidence that the representation is used. The authors state that the question of how far the results carry to natural language is open (Section 7).
