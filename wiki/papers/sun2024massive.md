---
type: paper
title: "Massive Activations in Large Language Models"
authors: [Mingjie Sun, Xinlei Chen, J. Zico Kolter, Zhuang Liu]
year: 2024
venue: "First Conference on Language Modeling (COLM) 2024"
arxiv: "2402.17762"
summary: Reports that a few hidden-state activations in pretrained language models are orders of magnitude larger than the median, act as input-independent biases, and concentrate attention.
review: draft
---

## What it shows

- Names **massive activations**: hidden-state activations whose magnitude surpasses 100 and is at least or around 1,000 times the median magnitude of the same hidden state, of which there are at most a handful in a hidden state (Section 2 and Table 1).
- Reports them in LLaMA2-7B, LLaMA2-13B and Mixtral-8x7B, and in the further pretrained and instruction-tuned models of Appendix A, which include LLaMA2-70B, LLaMA3-8B and 70B, Phi-2, Mistral-7B, MPT-7B, Falcon-7B and the OPT and GPT-2 families (Section 2.1 and Appendix A).
- Locates them: they appear in very few fixed feature dimensions and at a few token positions, the starting token and, depending on the model, the first strong delimiter or certain low-semantics word tokens; they emerge abruptly in the early layers, stay nearly constant through the middle layers and diminish in the last few (Sections 2.1 and 2.2, Figures 4 and 29).
- Distinguishes them from the outlier features of Dettmers et al. 2022: a massive activation is one scalar at one token, while an outlier feature is a dimension whose values are large at most tokens, and the feature dimensions of the two do not overlap in LLaMA2-7B and 13B (Section 2.3).
- Shows that they act as fixed biases: setting the four massive activations of LLaMA2-7B to zero at the layer where they first appear makes the perplexity infinite, while setting them to their means changes perplexity and zero-shot accuracy by a negligible amount (Section 3 and Table 3).
- Reports that attention is concentrated on the tokens that carry massive activations, that the value updates from those tokens are nearly identical across queries, and so that they supply an implicit bias term in the attention output (Sections 4.1 and 4.2).
- Reports that a GPT-2 trained with explicit key and value bias vectors has no massive activations, at the same validation perplexity as the standard GPT-2 and one trained with a sink token (Section 4.3, Figures 9 and 10).
- Reports massive activations in the CLIP and DINOv2 ViT-L vision transformers but not in MAE ViT-L, and in a fixed register token of DINOv2-reg ViT-G; setting them to zero lowers the ImageNet accuracy of CLIP ViT-L from 75.5% to 59.8%, while setting them to their means leaves it at 75.5% (Section 5, Tables 4 and 5).

## Limits

- Every finding is an observation on released checkpoints or on GPT-2 models trained by the authors; the paper proves nothing about why massive activations arise.
- The causal claims rest on interventions at one layer of one model at a time: setting activations to zero or to their means, and training three GPT-2 models.
- The explicit-attention-bias experiment is run on GPT-2 only, and the paper says its experiments were limited to a small GPT-2 model for computational reasons (Section 7).
- The paper calls the values input-agnostic from the small variance of the massive activations across 100 sequences (Table 2); it does not test inputs outside natural text.
