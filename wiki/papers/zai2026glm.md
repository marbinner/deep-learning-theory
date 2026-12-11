---
type: paper
title: "GLM-5.3 model card"
authors: [Z.ai]
year: 2026
venue: "Hugging Face model card"
url: https://huggingface.co/zai-org/GLM-5.3
summary: "The model card of GLM-5.3, Zhipu AI's open-weight language model of August 2026 that shares the GLM-5.2 base model and is post-trained for coding and long-horizon tasks, with an emergent cyber capability."
review: draft
---

The model card is the README of the Hugging Face repository `zai-org/GLM-5.3`, which holds the released weights. The repository also holds the configuration file that the note cites, and the record of the repository gives its creation date and the number of parameters in its tensors.

## What it shows

- States that GLM-5.3 uses the same base model as GLM-5.2, that every gain comes from post-training, and that the model is much better than GLM-5.2 at complex coding and long-horizon tasks.
- Reports improvements over GLM-5.2 on the developer's in-house Z.ai Code Bench and on public benchmarks including Terminal Bench 3.0 and Agents' Last Exam, and state-of-the-art results on CyberGym for vulnerability discovery (Benchmark table).
- Gives the benchmark scores of GLM-5.3, GLM-5.2 and other models on sixteen coding, agentic and knowledge benchmarks, with the harness and sampling settings of all but ProgramBench in the footnotes.
- States that the thinking budget is controlled by a `reasoning_effort` parameter with three levels, `low`, `high` and `max`, which defaults to `max` (Note).
- Gives the citation of the GLM-5 technical report as the report to cite for GLM-5.3.

## Limits

The card describes post-training gains and evaluation results, not the architecture or the pre-training of the base model. It gives no number of layers, width, attention heads, experts or training tokens, and no optimizer, schedule, batch size or precision; those are read from the configuration file of the released weights; the card cites the GLM-5 report only as the paper to cite for GLM-5.3. It names no method of post-training, saying only that the gains come from post-training and that it scaled the post-training, so the entry names none. The card's licence is a custom one named `glm-5.3`, and the card links no licence text; the repository holds a `LICENSE` file.