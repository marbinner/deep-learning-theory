---
type: paper
title: "Explaining and Mitigating the Modality Gap in Contrastive Multimodal Learning"
authors: ["Can Yaras", "Siyi Chen", "Peng Wang", "Qing Qu"]
year: 2026
arxiv: "2412.07909"
summary: Characterizes the gradient-flow dynamics of the modality gap in contrastive multimodal learning, proves a slow-closure lower bound and an initial enlargement from mismatched pairs, and proposes methods to reduce the gap.
review: draft
---

## What it shows

- Under the setup of parallel embeddings, an exponential temperature parameterization $\beta(\nu)=\exp(\nu)$, a sufficiently large initial inverse temperature and a positive margin, the modality gap $\Delta$ of gradient flow on the symmetric cross-entropy contrastive loss satisfies $\Delta(t) \geq \Omega(1/\log(t)^2)$ for all $t \geq 0$, so closing the gap takes an impractically long time (Theorem 3.2).
- At random initialization with embeddings drawn uniformly from the sphere, the modality gap grows at $t=0$ — mismatched pairs enlarge it at early training stages — with the growth increasing in the initial inverse temperature (Theorem 3.3).
- Temperature scheduling, temperature reparameterization, a smaller learning rate for the temperature, and swapping features between modalities reduce the modality gap in experiments, and reducing the gap improves image-text retrieval performance (Sections 3.1 and 4).

> [!notation]
> - $\beta$ — the inverse temperature of the contrastive loss: $\beta(\nu) = 1/\tau(\nu) = \exp(\nu)$, with $\tau$ the temperature and $\nu$ a learnable parameter.
> - $\tau$ — the temperature of the contrastive loss: $\tau(\nu) = 1/\beta(\nu)$.
> - $\nu$ — the learnable parameter of the inverse temperature; $\beta(\nu) = \exp(\nu)$.
> - $\Delta$ — the modality gap: the distance between the centers of the two modalities in the shared embedding space.
> - $E_{\mathrm{X}}$, $E_{\mathrm{Y}}$ — the $\ell_2$-normalized embedding matrices of the two modalities; the source writes them `{\bm{H}}_{X}`, `{\bm{H}}_{Y}`.
> - $\overline{\alpha}$ — the positive margin of the analysis: the minimum gap between matched and mismatched pairs, assumed for all $t \geq 0$.

## Limits

- The theory assumes parallel embeddings of the two modalities, which the source says can be broken to mitigate the gap (Section 2, Section 4).
- The lower bound of Theorem 3.2 assumes a positive margin $\overline{\alpha}$ throughout training and a sufficiently large initial inverse temperature; the source says the margin assumption "can be relaxed in practice" (Section 3.1).
- The rate of Theorem 3.2 depends on the choice $\beta(\nu) = \exp(\nu)$; changing the parameterization or scheduling the temperature changes the rate (Section 3.1, Appendix C).
- The experiments train on MSCOCO with a matched training set; the source does not vary the fraction of mismatched pairs during training.