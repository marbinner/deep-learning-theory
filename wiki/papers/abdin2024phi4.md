---
type: paper
title: "Phi-4 Technical Report"
authors: [Marah Abdin, Jyoti Aneja, Harkirat Behl, Sébastien Bubeck, Ronen Eldan, Suriya Gunasekar, Michael Harrison, Russell J. Hewett, Mojan Javaheripi, Piero Kauffmann, James R. Lee, Yin Tat Lee, Yuanzhi Li, Weishung Liu, Caio C. T. Mendes, Anh Nguyen, Eric Price, Gustavo de Rosa, Olli Saarikivi, Adil Salim, Shital Shah, Xin Wang, Rachel Ward, Yue Wu, Dingli Yu, Cyril Zhang, Yi Zhang]
year: 2024
venue: "arXiv preprint"
arxiv: "2412.08905"
summary: The technical report of Phi-4, Microsoft's 14-billion-parameter decoder-only language model, on its synthetic-data-centric training recipe, its pretraining and midtraining details, and its post-training with SFT and two rounds of DPO.
review: draft
---

## What it shows

- Phi-4 is a 14B-parameter decoder-only transformer that closely follows the phi-3-medium architecture, with the tiktoken tokenizer at a padded vocabulary of 100,352 tokens and full attention over the 4K context length instead of phi-3-medium's 2K sliding window, the context extended to 16K in midtraining (Section 3).
- It was pretrained for approximately 10T tokens with linear warm-up and decay schedules, a peak learning rate of 0.0003, constant weight decay of 0.1 and a global batch size of 5760, and then midtrained for 250B tokens on a mixture of 30% long-context data and 70% recall tokens, raising the context from 4K to 16K and the rotary base frequency to 250K (Sections 3 and 3.3).
- The pretraining mixture allocates 40% of its tokens to synthetic data, 15% each to filtered web and web rewrites, 20% to code and 10% to targeted acquired sources such as academic data and books; the 50 broad types of synthetic datasets accumulate to about 400B unweighted tokens on their own (Section 2.2), and Table 5 gives web rewrites 290B unique tokens of their own (Sections 2.2 and 3.2, Table 5).
- Post-training is one round of SFT on about 8B tokens, then two rounds of DPO: the first on pairs built by Pivotal Token Search, which targets single tokens that change the probability of a correct completion by at least a threshold, and the second, judge-guided, on pairs whose responses come from GPT-4o, GPT-4t and the model and which GPT-4o labels, of about 850k gathered pairs (Sections 4.1 and 4.2, Table 8).
- On OpenAI's simple-evals and other benchmarks phi-4 exceeds its teacher GPT-4o on GPQA and MATH, and scores well above its weight class on the November 2024 AMC-10/12 contests, which postdate all its training data (Sections 1 and 6, Table 1).

## Limits

- The report does not state the number of layers, the width, the feed-forward width, the head counts or the head dimension of the architecture; it says only that it closely follows phi-3-medium. The model card adds the training hardware (1920 H100-80G GPUs, 21 days) and the 9.8T-token training-data total, neither of which the report states.
- The report does not name the optimizer, the attention pattern (its "full attention" replaces phi-3-medium's sliding window but does not say whether keys and values are shared), the normalization layers or the feed-forward activation; those come from the published configuration file of the released weights.
- The benchmark comparisons are the authors' own, run in the simple-evals framework and in an internal one; the report discusses contamination and the limits of benchmarks in Section 5.
