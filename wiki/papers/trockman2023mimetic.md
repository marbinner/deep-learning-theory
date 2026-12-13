---
type: paper
title: "Mimetic Initialization of Self-Attention Layers"
authors: [Asher Trockman, J. Zico Kolter]
year: 2023
venue: "International Conference on Machine Learning (PMLR 202)"
arxiv: "2305.09828"
summary: Initializes the self-attention weights of a transformer to mimic weight patterns seen in pretrained vision transformers, improving from-scratch training of vanilla Vision Transformers on small datasets.
review: draft
---

## What it shows

- Proposes mimetic initialization for the self-attention layers of a Vision Transformer: the product of the query and key weights is set to approximately a scaled Gaussian plus a positive multiple of the identity, and the product of the value and output-projection weights to approximately a Gaussian minus a positive multiple of the identity, the factors recovered by singular value decomposition (Sections 3-4, Eqs. (1)-(7)).
- Observes in ImageNet-pretrained ViTs that the diagonal of the query-key product is noticeably positive and that of the value-projection product noticeably negative (Section 3, Figure 1); the pattern is considerably different in a pretrained GPT-2 (Figure 7, shown with Section 7), where the value-projection product becomes positive in deeper layers.
- Reports that training vanilla ViTs from scratch with this initialization reaches higher accuracy on CIFAR-10, ImageNet-1k, CIFAR-100, Tiny ImageNet and SVHN (the paper prints the CIFAR-10 sweep as Table 1, in Section 4, though its text calls it Table 4; ImageNet is Table 3 and the other datasets Table 4, both in Section 5), and smaller gains on char- and word-level Penn TreeBank and WikiText-103 (Section 7, Table 6).
- Requires sinusoidal position embeddings: with random rather than sinusoidal ones the initialization loses about 3% accuracy on CIFAR-10 (Section 5.1, Table 2).
- Shows the initialization beats T-Fixup, ZerO, LayerScale and its LayerScale variant in the paper's CIFAR-10 setting (Section 6, Table 5), and derives the expected attention map under the initialization as a softmax of a multiple of the identity plus a multiple of the position Gram matrix (Section 4, Eq. (8)), which the paper says may bias attention towards mixing nearby tokens.

## Limits

- The gains are empirical, measured in the paper's own training pipelines; the paper proves no property of the initialization. The explanations it offers (near-identity attention maps, the LayerScale analogy, the convolution analogy) are hypotheses (Section 6).
- The scheme is tuned on CIFAR-10 with a ViT-Tiny and a fixed pipeline; the language-modeling gains are small (Sections 5.1, 7).
