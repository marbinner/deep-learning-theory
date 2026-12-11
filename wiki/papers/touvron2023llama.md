---
type: paper
title: "LLaMA: Open and Efficient Foundation Language Models"
authors:
  - Hugo Touvron
  - Thibaut Lavril
  - Gautier Izacard
  - Xavier Martinet
  - Marie-Anne Lachaux
  - Timothée Lacroix
  - Baptiste Rozière
  - Naman Goyal
  - Eric Hambro
  - Faisal Azhar
  - Aurelien Rodriguez
  - Armand Joulin
  - Edouard Grave
  - Guillaume Lample
year: 2023
venue: "arXiv preprint arXiv:2302.13971"
arxiv: "2302.13971"
summary: Introduces LLaMA, four autoregressive language models from 7B to 65B parameters trained only on publicly available data, showing that a 13B model outperforms GPT-3 on most benchmarks and that a 7B model keeps improving past 1T tokens.
review: draft
---

## What it shows

- It introduces LLaMA, a collection of foundation language models ranging from 7B to 65B parameters, trained on trillions of tokens of publicly available data exclusively, and states that LLaMA-13B outperforms GPT-3 (175B) on most benchmarks and LLaMA-65B is competitive with Chinchilla-70B and PaLM-540B (Abstract).
- It motivates the training on more tokens than the Chinchilla law prescribes by the inference budget: given a target performance, the preferred model is the fastest at inference, and the report finds that the performance of a 7B model keeps improving past 1T tokens, although Hoffmann et al. 2022 recommends 200B tokens for a 10B model (Section 1).
- It trains on a mixture of seven publicly available sources, with the restriction that the data be publicly available and compatible with open sourcing: English CommonCrawl (67%, five 2017–2020 dumps preprocessed with the CCNet pipeline), C4 (15%), GitHub projects under Apache, BSD and MIT licenses (4.5%), Wikipedia in 20 Latin- or Cyrillic-script languages (4.5%), the Gutenberg Project and Books3 (4.5%), processed arXiv LaTeX (2.5%) and Stack Exchange (2%); the dataset contains roughly 1.4T tokens, each used once except Wikipedia and Books at about two epochs (Section 2.1, Table 1).
- It tokenizes the data with byte-pair encoding, using the SentencePiece implementation, splitting all numbers into individual digits and falling back to bytes for unknown UTF-8 characters (Section 2.1).

> [!notation]
> - $\beta_1$, $\beta_2$ — the exponential decay rates of the first and second moment estimates of [[AdamW]], set to $0.9$ and $0.95$; the source writes them `${\beta}_{1}=0.9,\beta_{2}=0.95$`.
- It changes three things in the Transformer architecture, each taken from another model (Section 2.2): pre-normalization with RMSNorm instead of post-normalization [GPT-3], the SwiGLU activation with a feed-forward dimension of $\frac{2}{3}4d$ instead of PaLM's $4d$ [PaLM], and rotary positional embeddings (RoPE) at every layer in place of absolute positional embeddings [GPT-Neo, the bracket the paper writes; the reference it cites behind it is the GPT-NeoX paper, Black et al. 2022]. Table 2 gives the four sizes: 6.7B, 13.0B, 32.5B and 65.2B parameters, with dimensions 4096, 5120, 6656 and 8192, 32, 40, 52 and 64 heads, 32, 40, 60 and 80 layers, learning rates 3.0e-4 and 1.5e-4, a batch size of 4M tokens for every size, and 1.0T or 1.4T tokens.
- It trains with AdamW ($\beta_1 = 0.9$, $\beta_2 = 0.95$), a cosine learning-rate schedule that ends at 10% of the maximal learning rate, weight decay 0.1, gradient clipping 1.0 and 2,000 warmup steps; Section 2.3 says the learning rate and the batch size vary with the model size, while Table 2 and Figure 1 give 4M tokens for every size (Section 2.3, Table 2).
- It speeds training up with an efficient implementation of causal multi-head attention from the xformers library, with recomputed activations reduced by a manual backward function and model and sequence parallelism; when training the 65B model, on 2048 A100 GPUs with 80GB of RAM the code processes around 380 tokens/sec/GPU, so training on 1.4T tokens takes approximately 21 days (Section 2.4).
- It reports the benchmarks: LLaMA-65B outperforms Chinchilla-70B on all reported common-sense benchmarks but BoolQ and surpasses PaLM-540B everywhere but BoolQ and WinoGrande (Section 3.1, Table 3); LLaMA-65B reaches state-of-the-art exact match on NaturalQuestions and TriviaQA and LLaMA-13B is competitive with GPT-3 and Chinchilla despite being 5–10× smaller, running on a single V100 at inference (Sections 3.2, Tables 4 and 5); LLaMA-65B outperforms Minerva-62B on GSM8k without finetuning on mathematical data (Section 3.4, Table 7); and LLaMA with 13B parameters and more outperforms LaMDA 137B on HumanEval and MBPP (Section 3.5, Table 8). On MMLU five-shot, LLaMA-65B is behind Chinchilla-70B and PaLM-540B by a few percent on average, which the report offers as a potential explanation: its smaller amount of books and academic papers (Section 3.6, Table 9).
- It briefly finetunes the 65B model on instructions following the protocol of Chung et al. 2022, obtaining LLaMA-I at 68.9% on five-shot MMLU, above instruction-finetuned models of moderate size but far from the 77.4% of GPT code-davinci-002 (Section 4, Table 10).
- It evaluates bias and toxicity: on RealToxicityPrompts the scores are comparable to the literature and toxicity increases with model size, especially for respectful prompts (Section 5.1, Table 11); on CrowS-Pairs LLaMA-65B compares slightly favourably to GPT-3 and OPT-175B on average, with the largest bias in the religion category, +10% compared to OPT-175B (Section 5.2, Table 12); on WinoGender the model resolves "their/them/someone" co-references better than gendered pronouns, and more errors on "gotcha" cases, which the report reads as capturing societal biases related to gender and occupation (Section 5.3, Table 13); on TruthfulQA LLaMA-65B scores higher than GPT-3 in both categories but the rate of correct answers is still low (Section 5.4, Table 14).
- It estimates the carbon footprint of the four models in the same data center, from 82,432 GPU-hours for the 7B model to 1,022,362 for the 65B on A100-80GB, and estimates that developing all the models cost around 2,638 MWh and 1,015 tCO2eq (Section 6, Table 15).

## Limits

- The report gives no context length, no vocabulary size, no head dimension and no exact parameter counts: the sizes are the rounded numbers of Table 2 (6.7B, 13.0B, 32.5B, 65.2B), and the feed-forward width is given as the rule $\frac{2}{3}4d$ and not as a number.
- The comparisons with other models read their numbers from the corresponding papers (Sections 3.1 to 3.6), not from reruns, and on some benchmarks the compared numbers are read from figures (Table 8 marks them with an asterisk).
- The instruction finetuning is a single experiment on one protocol, which the report says is not the focus of the paper (Section 4).
- The toxicity and bias evaluations are on the benchmarks the responsible-AI community provides, which the report says are not sufficient to fully understand the risks of the models (Section 5); the RealToxicityPrompts scores depend on a third-party API whose pipeline the authors do not control (Section 5.1).
- The carbon estimate assumes a US national average carbon intensity factor of 0.385 kg CO2eq per KWh and a PUE of 1.1, and compares the models as if trained in the same data center (Section 6).
- The weights were released to the research community under a request form and a non-commercial bespoke licence; the paper says the data is compatible with open sourcing but does not itself state the licence of the weights.