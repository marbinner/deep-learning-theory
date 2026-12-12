---
type: paper
title: "Phi-2: The surprising power of small language models"
authors: [Mojan Javaheripi, Sébastien Bubeck]
year: 2023
venue: "Microsoft Research Blog"
url: https://www.microsoft.com/en-us/research/blog/phi-2-the-surprising-power-of-small-language-models/
summary: "Microsoft's announcement of Phi-2, dated 12 December 2023: a 2.7-billion-parameter base language model trained on 1.4T tokens of synthetic and filtered web data, with no RLHF or instruction tuning."
review: draft
---

## What it shows

- Phi-2 is a 2.7-billion-parameter language model announced on 12 December 2023, with performance among base models below 13 billion parameters (opening paragraphs).
- It is a Transformer-based model with a next-word prediction objective, trained on 1.4T tokens from multiple passes on a mixture of synthetic and web datasets for natural language and coding, for 14 days on 96 A100 GPUs (Training Details).
- Its training data are synthetic datasets built to teach common sense reasoning and general knowledge, augmented with web data filtered for educational value and content quality (Key Insights Behind Phi-2).
- The model starts from the 1.3-billion-parameter Phi-1.5 and embeds its knowledge in Phi-2, a scaled knowledge transfer that the authors say accelerates training and raises benchmark scores (Key Insights Behind Phi-2).
- Phi-2 is a base model that has not been aligned with reinforcement learning from human feedback and has not been instruction fine-tuned (Training Details).

## Limits

- The announcement gives no layer count, width, attention-head count, feed-forward width, vocabulary, context length, optimizer, learning-rate schedule, batch size or training precision; the architecture numbers come from the published configuration file of the released weights.
- It reports benchmark averages that the authors ran themselves and does not describe the evaluation protocol in detail.
- It gives no licence and no exact parameter count beyond "2.7 billion"; the model card of the released weights gives the licence and the training-data details.
