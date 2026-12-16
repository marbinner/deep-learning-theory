---
type: paper
title: "Transformer Layers as Painters"
authors: [Qi Sun, Marc Pickett, Aakash Kumar Nain, Llion Jones]
year: 2024
venue: "arXiv preprint"
arxiv: "2407.09298"
summary: Studies frozen pretrained transformers under skipping, reordering, repeating and parallelizing layers, finding middle layers share a representation space and tolerate some reordering but are not interchangeable.
review: draft
---

## What it shows

- Compares the hidden states of layers of Llama2-7B, Llama2-13B and BERT-Large and reports high average cosine similarity among middle layers, with the first and last few layers distinct (Section 3.1, Figure 3).
- Tests skipping middle layers, sending the output of layer `N` to layer `N+M`: reports graceful degradation for Llama2-7B and BERT-Large, with skipping early layers catastrophic (Section 3.2, Figure 4), and similar retained-performance trends across Llama2-7B, 13B and 70B (Appendix A.1).
- Reports that Llama2-7B is fairly robust to switching neighbouring layers except at the first and last few layers, measured on Open-LAMBADA (Section 3.1, Figure 2).
- Replaces middle layers by repeated copies of the center layer and reports rapid decay to chance, worse than skipping; reversing or randomly permuting middle layers degrades gracefully; running middle layers in parallel degrades gracefully except on math-heavy benchmarks (Sections 3.3-3.6, Figures 5-8, 11).
- Reports that fine-tuning after skipping helps when fewer than about 30% of layers are skipped and hurts when more are skipped on Llama2-7B and ARC (Appendix A.2).

## Limits

The experiments are on frozen pretrained checkpoints, except that the main-text BERT-Large GLUE evaluation includes a standard fine-tuning step; Appendix A.9 adds results with the model frozen and only an output head fine-tuned. The paper offers no theorem and leaves the explanation for the robustness to future work; it suggests residual connections as a possible cause. Its benchmarks are not all equally affected: reasoning and math tasks degrade more steeply than semantic tasks under reordering, and GSM8K is an exception to the graceful degradation of parallel layers.
