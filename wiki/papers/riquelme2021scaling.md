---
type: paper
title: "Scaling Vision with Sparse Mixture of Experts"
authors: [Carlos Riquelme, Joan Puigcerver, Basil Mustafa, Maxim Neumann, Rodolphe Jenatton, André Susano Pinto, Daniel Keysers, Neil Houlsby]
year: 2021
venue: "Advances in Neural Information Processing Systems 34 (NeurIPS 2021)"
arxiv: "2106.05974"
summary: "Introduces V-MoE, a sparse mixture-of-experts Vision Transformer trained up to 14.7B parameters on JFT, showing expert models beat dense ViT counterparts at matched or lower training compute."
review: draft
---

## What it shows

- The mixture-of-experts layer as a weighted sum of expert outputs, $\mathrm{MoE}(\mathbf{x}) = \sum_{i=1}^{E} g(\mathbf{x})_i\, e_i(\mathbf{x})$: as defined it is still a dense network, and it becomes sparse — with super-linear scaling of parameters over compute — only when the routing function $g$ assigns few, $k \ll E$, non-zero weights per input (Section 2.1).
- Expert models provide notable gains across all model sizes for only a mild increase in FLOPs: V-MoE-L/16 Every-2 (3.4B parameters, 2.17k ExaFLOPs) reaches JFT precision@1 57.65 against 56.68 for ViT-H/14 (656M parameters, 4.27k ExaFLOPs), and V-MoE-H/14 Every-2 (7.2B, 5.79k ExaFLOPs) reaches 60.62 (Table 7, Section 3.3).
- The 14.7B-parameter V-MoE-15B reaches 90.35% on ImageNet after fine-tuning and 82.78% 5-shot, at 33.9k ExaFLOPs, against 90.2% for Meta Pseudo-Labels at 22.5k TPUv3-core-days (Table 7, Section 3.6).
- In the limit of routing collapse to a single expert, the model is no more powerful than a dense model; the paper combats this with a fixed buffer capacity and auxiliary load-balancing losses (Section 2.4).
- With Batch Prioritized Routing and a low capacity ratio, V-MoE models beat the dense ViT-H performance using less than half the FLOPs and less than 60% of the runtime at inference, and match dense performance while saving around 20% of training FLOPs (Section 4.2, Tables 15–16).
- Analysis of the trained models: in deeper layers experts specialize in discriminating between small sets of ImageNet classes, while earlier layers focus on aspects common to all classes (Section 5, Figure 14).

## Limits

- The results are empirical: the paper trains and measures models, and proves no theorem about what the models can represent.
- The comparison of V-MoE with ViT is at the compute and parameter budgets the paper ran; the gains are stated for those settings (Section 3.3).
- Routing collapse is described as a failure mode the training recipe combats, not as a proven property of the trained models (Section 2.4).
- The vision models are Vision Transformers on image classification; the paper does not test language.

> [!notation]
> - $\mathrm{MoE}$ — the mixture-of-experts layer of the source: the weighted sum of the expert outputs, as its Eq. in Section 2.1 defines it.
> - $\mathbf{x}$ — the input to the layer: a vector in $\mathbb{R}^D$, as the source defines it.
> - $E$ — the number of experts of the layer, as the source defines it.
> - $g$ — the routing function of the layer: it prescribes the input-conditioned weight for the experts, as the source defines it.
> - $e_i$ — the function computed by expert $i$ of the layer, as the source defines it.
> - $D$ — the ambient dimension of the input to the layer, as the source defines it.