---
type: paper
title: "Scaling and evaluating sparse autoencoders"
authors: [Leo Gao, Tom Dupré la Tour, Henk Tillman, Gabriel Goh, Rajan Troll, Alec Radford, Ilya Sutskever, Jan Leike, Jeffrey Wu]
year: 2024
venue: "arXiv preprint"
arxiv: "2406.04093"
summary: Trains TopK sparse autoencoders up to sixteen million latents on GPT-4 activations, finds power-law scaling laws in dictionary size and sparsity, and proposes metrics of latent quality beyond reconstruction.
review: draft
---

## What it shows

- Uses TopK ($k$-sparse) autoencoders, following Makhzani and Frey (2013), which keep the $k$ largest latents and drop the $\ell_1$ penalty, and finds that they improve the reconstruction-sparsity frontier over ReLU autoencoders.
- Finds a joint power law for reconstruction loss in the number of latents and the sparsity level, and studies how the number of latents needed grows with the size of the subject language model.
- Introduces four metrics of autoencoder quality beyond reconstruction: downstream loss after substituting the reconstruction, probe loss on 61 binary classification tasks, explainability of latent activations by precision and recall, and the sparsity of the effects of ablating a latent.
- Discusses the fraction of loss recovered from a zero-ablation baseline, warns that the baseline makes even a poor reconstruction score high, and proposes the fraction of pretraining compute needed for a comparable loss instead.
- Finds that larger autoencoders generally improve on these metrics, while the effect of the number of active latents is mixed: more active latents make token-pattern explanations worse but probe loss and ablation sparsity better.

## Limits

The metrics are proxies, and the paper says that much remains to be understood about which of them track downstream applications. The explainability metric uses a cheap n-gram method rather than a full language-model explanation, and the probe metric is noisy. The evidence is for GPT-2 small and the GPT-4 family, at a context length of 64 tokens.
