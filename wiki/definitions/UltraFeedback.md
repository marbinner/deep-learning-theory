---
type: definition
kind: object
family: dataset
summary: "A preference dataset of 255,864 single-turn instructions completed by four models each, which GPT-4 rated on four aspects with scalar scores and textual critiques, used to train reward models and to align language models."
axis: data
source: "[[cui2023ultrafeedback]]"
locator: "Sections 2.2-2.6 and 3"
modality: text
task: "The quality of a model response to an instruction, rated by GPT-4 on four aspects: scalar scores from 1 to 5 on instruction-following, truthfulness, honesty and helpfulness, each with a rationale on how the response should be scored; a separate textual critique gives guidance on how to improve the completion; a release turns the ratings into pairs of preferred and dispreferred responses."
examples: 255864
input-size: "A single-turn instruction of text; the source reports an average of 185.1 tokens per prompt."
synthetic: yes
review: draft
---

**UltraFeedback** is a preference dataset of 255,864 single-turn user-assistant conversations: 63,967 instructions were drawn from six public datasets, each was completed by four responses sampled from a pool of 17 language models of different sizes and series, and GPT-4 rated every response with scalar scores from 1 to 5 on four aspects — instruction-following, truthfulness, honesty and helpfulness — each with a rationale on how the response should be scored, and also wrote a separate textual critique of it giving guidance on how to improve the completion, over 1 million feedback items in total; the source's Table 1 counts 340,025 comparison pairs and 255,864 critiques in the dataset. The source's experiments use it to train the reward model UltraRM from LLaMA2-13B and to align a LLaMA-based model with best-of-$n$ sampling and PPO ([[cui2023ultrafeedback]], Sections 2.6, 3); the released dataset is on Hugging Face under the MIT licence as [openbmb/UltraFeedback](https://huggingface.co/datasets/openbmb/UltraFeedback).

```quote
We finally present UltraFeedback, a large-scale, high-quality, and diversified AI feedback dataset, which contains over 1 million GPT-4 feedback for 250k user-assistant conversations from various aspects. [...] After generating $255,864$ model completions based on the $63,967$ instructions, we employ GPT-4 to provide two types of feedback for each completion: (1) scalar scores that indicate the fine-grained quality regarding multiple aspects, and (2) textual critique that gives detailed guidance on how to improve the completion. These lead to over 1 million feedback data in total.
```

## Remarks

- The instructions come from six public datasets: all of TruthfulQA and FalseQA, 10k each from Evol-Instruct and UltraChat, 20k from ShareGPT, and a stratified sample from FLAN (3k from its "CoT" subset and 10 per task for the other three subsets), for 63,967 in total (Section 2.2). Each instruction was completed by four models randomly drawn from a pool of 17: the commercial GPT-4, gpt-3.5-turbo and Bard, ten LLaMA-series models and four non-LLaMA models, each completion also carrying a sampled principle prompt that induces a behaviour (Section 2.3).
- The scalar rating of each response covers the four aspects, each on a documented scale from 1 to 5, and is given together with a rationale on how the response should be scored (Section 2.4, technique 4); the critique is a separate textual prompt, generated from an overall perspective (Section 2.4). The paper's introduction describes GPT-4 as giving a "detailed textual critique before scores as chain-of-thought rationales" (line 108), which places the critique before the scores and calls the rationale the chain-of-thought; the body follows the paper's own split of the two, a scalar rating with its rationale and a separate textual critique. The dataset family has no property for the annotations, so the body records them.
- The dataset holds the ratings and not preference pairs; the source's own use turns the fine-grained scores into a preference score by averaging the aspects, and its reward-model training set holds 340,025 pairs from UltraFeedback (Section 2.6, Appendix E.1). `examples` counts the conversations of the source dataset, 255,864, as the source states.
- The responses and the feedback are generated, not collected: 17 language models wrote the 255,864 completions, and GPT-4 wrote the ratings and critiques, while the 63,967 instructions were sampled from six existing public datasets. The catalogue's `synthetic` records that the examples are generated, not that every part of them is, as the Alpaca entry does, so the entry records `synthetic: yes`. The dataset has no classes: the task is to rate the quality of a response, not to assign one of a set of labels, so `classes` is left empty.
- The licence is not the paper's: the [dataset card](https://huggingface.co/datasets/openbmb/UltraFeedback) states the MIT licence, the paper states none, and the dataset family has no property for a licence, so the body names it from the card.
- No figure of the wiki shows this page's subject, so the page shows none.
