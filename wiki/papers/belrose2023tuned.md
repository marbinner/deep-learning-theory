---
type: paper
title: "Eliciting Latent Predictions from Transformers with the Tuned Lens"
authors: [Nora Belrose, Igor Ostrovsky, Lev McKinney, Zach Furman, Logan Smith, Danny Halawi, Stella Biderman, Jacob Steinhardt]
year: 2023
venue: "arXiv preprint"
arxiv: "2303.08112"
summary: Introduces the tuned lens, an affine probe per layer trained to match the final-layer distribution, and finds it more predictive, less biased and more causally faithful than the logit lens on models up to 20B parameters.
review: draft
---

## What it shows

- Defines the logit lens as the model's own final read-out applied to an intermediate hidden state, with the contributions of the later layers left out, and reports that it fails to elicit plausible predictions from the GPT-Neo family, BLOOM 560M and OPT 125M.
- Measures the bias of a lens as the KL divergence between the distribution it assigns to a token, averaged over positions and sequences, and the one the final layer assigns, and finds the logit lens biased by around 4 to 5 bits for most layers of GPT-Neo-2.7B.
- Introduces the tuned lens: a separate affine transformation for each layer, trained by gradient descent to minimize the KL divergence between its distribution and the final layer's, and reports lower perplexity and lower bias than the logit lens across the models it evaluates.
- Finds that tuned-lens translators transfer to nearby layers with a small increase in cross-entropy, and that a lens trained on a base model transfers to a fine-tuned version of it.
- Introduces causal basis extraction, which finds the directions whose erasure moves a lens the most, and reports that the directions important to the tuned lens at layer 18 of Pythia 410M are also important to the model, with a Spearman correlation of 0.89 between the two influences.
- Measures stimulus-response alignment through a weighted Aitchison inner product, and finds interventions on the tuned lens's principal subspace move the model's output more in the same direction than interventions on the logit lens's.
- Applies the prediction trajectory to prompt-injection detection on Pythia 12B, to example difficulty, and to reproducing the finding of [[halawi2023overthinking]] that early-layer predictions can be more accurate than the final layer's under incorrect demonstrations.

## Limits

- The translators are trained, one per layer, so the tuned lens is not applicable to a pretrained model out of the box as the logit lens is; the paper reports that a full set of probes trains in under an hour on one node.
- The causal evidence is a correlation of influences at one layer of one model (Pythia 410M, layer 18) plus an alignment measure; the paper does not show that the tuned lens recovers the computation the model performs.
- The applications are reported for the models and tasks named in each table, and the prompt-injection detector does not beat the simplified relative Mahalanobis baseline on every task.
- A later version of the paper reports that the tuned lenses of earlier versions were undertrained, because the optimizer it used then was slow, and that lenses trained with the Muon optimizer reach much lower KL divergence.
