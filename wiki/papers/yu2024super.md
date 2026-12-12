---
type: paper
title: "The Super Weight in Large Language Models"
authors: [Mengxia Yu, De Wang, Qi Shan, Colorado J Reed, Alvin Wan]
year: 2024
venue: "arXiv preprint"
arxiv: "2411.07191"
summary: Finds that pruning one scalar weight of an early down-projection matrix destroys a language model, that it creates the massive activation of its channel, and that preserving it helps quantization.
review: draft
---

## What it shows

- Defines a **super weight**: a single scalar weight in the down projection of an early MLP layer whose removal destroys the model's ability to generate text, although it is not the largest weight of the matrix (Section 3 and Table 1).
- Reports the coordinates of the super weights of Llama-7B, Llama-13B, Llama-30B, Llama2-7B, Llama2-13B, Mistral-7B, OLMo-1B, OLMo-7B and Phi-3-mini, at most six per model, all in `mlp.down_proj`; instruction fine-tuning leaves their positions unchanged (Section 3.1 and Table 2).
- Reports that pruning the super weight of Llama-7B raises the perplexity on WikiText-2 from 5.67 to 1,211.11 and lowers the average zero-shot accuracy from 70.11% to 35.14%, while pruning the other 7,000 largest weights leaves the average at 69.22% (Table 1).
- Reports that pruning the super weight reduces the magnitude of the massive activation of the same channel by 75%, and that restoring that activation recovers about 42% of the lost quality, so that the super weight operates only partly through the activation (Section 3.2 and Figure 4).
- Reports that removing the super weight multiplies the probability of stopwords in the output distribution by 2 to 10 and lowers the probability of non-stopwords, so that stopwords dominate the top of the distribution (Section 3.2 and Figure 5).
- Shows that holding out the super activation and restoring it in half precision makes 8-bit round-to-nearest activation quantization retain over 70% of SmoothQuant's improvement on the Llama models, without calibration data (Section 4.1 and Table 3).

## Limits

- The mechanism is established by pruning and restoring weights and activations in released checkpoints; the paper gives no derivation of why the super weight forms during pretraining.
- The claim that the super activation persists at the same magnitude and position regardless of the prompt is illustrated on the prompt of Figure 4, not measured over a corpus.
- The quantization experiments cover the Llama, Llama2, Mistral and OLMo families at 1B to 30B parameters, and the quality of the quantized models is measured by perplexity on WikiText-2 and C4 and by zero-shot accuracy.
- The paper reports that attention sinks persist when the super weights are removed (Appendix A.5), which it says was contrary to its hypothesis.
