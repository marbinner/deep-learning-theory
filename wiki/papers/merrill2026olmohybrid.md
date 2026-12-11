---
type: paper
title: "Olmo Hybrid: From Theory to Practice and Back"
authors: [William Merrill, Yanhong Li, Tyler Romero, Anej Svete, Caia Costello, Pradeep Dasigi, Dirk Groeneveld, David Heineman, Bailey Kuehl, Nathan Lambert, Chuan Li, Kyle Lo, Saumya Malik, DJ Matusz, Benjamin Minixhofer, Jacob Morrison, Luca Soldaini, Finbarr Timbers, Pete Walsh, Noah A. Smith, Hannaneh Hajishirzi, Ashish Sabharwal]
year: 2026
venue: "arXiv preprint"
arxiv: "2604.03444"
summary: Trains Olmo Hybrid 7B, a 7B-parameter model of three Gated DeltaNet layers to one attention layer, shows that it outperforms Olmo 3 7B, and argues that the extra expressivity explains the gain.
review: draft
---

> [!notation]
> - $\mathsf{TC}$ — the class of problems decided by constant-depth, polynomial-size boolean circuits with majority gates; $\mathsf{TC}^{0}$ is the class at depth constant in the input length.
> - $\mathsf{NC}$ — the class of problems decided by polynomial-size boolean circuits of bounded fan-in; $\mathsf{NC}^{1}$ allows logarithmic depth.

## What it shows

- Olmo Hybrid 7B, a hybrid model that replaces 75% of the attention layers of Olmo 3 7B with Gated DeltaNet layers at a 3:1 ratio, with the Gated DeltaNet extended by negative eigenvalues (Section 2.1, Definition 1).
- The model has 7.0B parameters, 30 heads, a key and query head dimension of 96 and a value head dimension of 192, and was trained on up to 6T tokens with a standard cosine schedule to 10% of the peak learning rate (Sections 2.1-2.2 and Appendix A.1).
- During pretraining it reaches the same Common Crawl loss in 35% fewer tokens and the same MMLU accuracy in 49% fewer tokens as Olmo 3 7B (Figure 1); after mid-training it outperforms Olmo 3 7B on the domain-specific evaluations of OlmoBaseEval and on MMLU Pro and BBH, while losing slightly on LBPP and DM Math (Table 2), and after long-context extension with DroPE it scores 85.0 on RULER 64k against 70.9 for Olmo 3 7B (Table 3).
- Theorems showing that hybrid attention and Gated DeltaNet models express state-based recall, which neither a pure transformer nor a pure Gated DeltaNet model can express under the standard conjecture $\mathsf{TC}^{0}\neq\mathsf{NC}^{1}$ for transformers, and that with polynomial padding they express every problem in $\mathsf{NC}^{1}$, including boolean formula evaluation, which neither of the pure models can express under the same conjecture (Sections 3.3-3.4); the paper presents state-based recall as a subtask of code evaluation. A controlled scaling study in which hybrids scale more efficiently than transformers at sizes from 60M to 1B parameters (Section 4).
- An argument that greater expressivity can improve scaling efficiency, with a formal model of the effect (Section 4.2 and Appendix E).

## Limits

- The large-scale comparison is one pretraining run of each architecture, which the paper calls a largely clean comparison and complements with controlled experiments at smaller scale (Sections 2.3 and 4.1).
- The scaling study is at 60M to 1B parameters, and the paper extrapolates the fitted scaling laws to the 7B run (Section 4); it reports that the extrapolation is strong but less certain at the lowest losses (Section 4.1).
- The theoretical results are about formal models under log-precision arithmetic, not about the trained network (Section 3).
- The report gives the architecture and the training recipe but not the licence, the release date or the exact parameter count of the released weights; the model card of the checkpoint ([[allenai2026modelcard]]) gives the licence and the token budget.
