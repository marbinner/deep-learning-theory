---
type: result
summary: GPT-2 models trained from scratch on both free recall and running span tasks develop a U-shaped serial position curve, while free recall alone yields primacy and running span alone yields recency.
rigor: empirical
provenance: published
source: "[[salvatore2025lost]]"
locator: "Section 3.1, Figure 3"
assumes: ["[[Free recall and running span memory tasks]]", "[[Models are trained from scratch from random initializations]]"]
unreported: [objective, algorithm]
shows: ["[[Lost in the middle]]"]
architectures: ["[[Transformers]]"]
review: draft
---

On the synthetic [[Free recall and running span memory tasks|free recall and running span memory tasks]] of 64 random nouns, models trained from scratch with the two tasks jointly develop a U-shaped serial position curve: GPT-2 Small and GPT-2 Large recall items best at the beginning and the end of the list and worst in the middle. Trained on free recall alone they show a primacy effect with near-perfect recall and a strong tendency to begin recall at the first item; trained on running span alone they show a recency effect with higher recall for items near the end. Llama-3.2 1B stays near ceiling on overall recall in the combined task, but its probability of first recall shows initiation from both the beginning and the end of the list. The authors also report that an autoregressive RNN seq2seq model shows primacy on free recall while a bidirectional T5 encoder–decoder has a flat recall curve, and that a masked sequence completion variant with uniform, recency-weighted and combined sampling reproduces the same patterns.

```quote
The most intriguing recall patterns emerge under the combined training regime. For GPT-2 models, the serial position curve shifts toward a U-shape, exhibiting both primacy and recency effects, which in turn resulted in a lost-in-the-middle behavior (Figure 3G). Though Llama-3.2 1B continues to perform nearly flawlessly on the overall recall performance (Figure 3G), its probability of first recall indicates that it initiates recall from both the beginning and the end of the list (Figure 3H), suggesting a change to its underlying recall behavior similar to that of the smaller GPT-2 models. This result provides further evidence that, in many instances, increased model complexity leads to a reduction in the lost-in-the-middle behavior (Guo and Vosoughi, 2024; Liu et al., 2023). These findings support our hypothesis that the lost-in-the-middle behavior can emerge from optimal adaptation to short-term and long-term information retrieval demands during model training.
```

## Method

The models are GPT-2 Small, GPT-2 Large and Llama-3.2 1B trained from random initializations on 100,000 randomly sampled sequences for 25 epochs. Each sequence has 64 items drawn from a vocabulary of nouns (or single symbols in the masked completion variant), with start and end tokens. Free recall asks for all items in any order, running span asks for the last $r$ items before a cue with $r$ drawn from 1 to 7, and the combined task asks for both; the target recall sequences are randomly shuffled to encourage order-agnostic recall. Serial position curves, probability of first recall and conditional response probability are measured as in the human memory literature.

> [!notation]
> - $r$ — the number of recent items requested in the running span task, drawn between 1 and 7 per trial.

## Remarks

This is an alternative-mechanism account: the paper explains the lost-in-the-middle curve as an adaptation to mixed long-term and short-term retrieval demands during training, with primacy additionally shaped by the autoregressive architecture and attention sinks, rather than by positional attention bias dominating a relevant document in a multi-document context. It does not test the multi-document question answering task or measure attention to relevant versus distracting documents, so it neither supports nor refutes the conjecture as stated. The experiments are small synthetic models and the larger Llama model is near ceiling.
