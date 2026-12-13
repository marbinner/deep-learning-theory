---
type: definition
kind: object
family: dataset
summary: "A crowd-sourced corpus of 161,443 assistant conversation messages, 152,867 human-submitted and 8,576 synthetic, in 35 languages, with 461,292 quality ratings."
axis: data
source: "[[kopf2023openassistant]]"
locator: "Abstract and Section 4"
modality: text
task: "Writing the next assistant reply in a conversation, given the preceding prompter and assistant messages; the corpus is also used to rank assistant replies and to train a reward model."
examples: 161443
classes:
input-size: "A conversation is a tree of free-form text messages of variable length; no fixed input size."
synthetic: no
review: draft
---

**OpenAssistant Conversations** (OASST1) is a crowd-sourced corpus of assistant-style conversations: each conversation is a message tree whose root is an initial prompt and whose nodes are text messages labelled by role, `prompter` or `assistant`, with each assistant message ranked against the other replies to its parent by human preference ([[kopf2023openassistant]], Section 2). The full release holds 161,443 messages in 66,497 conversation trees across 35 languages, annotated with 461,292 quality ratings; 10,968 of the trees are complete and hold 92,365 messages, 52,159 are incomplete trees that consist of a single initial prompt, and the release includes 8,576 synthetic messages among 152,867 human-submitted ones (Section 4). The corpus is used to fine-tune assistant models and to train reward models: in supervised fine-tuning the prompts are masked and the model is trained to predict the assistant replies (Appendix H).

```quote
In an effort to democratize research on large-scale alignment, we release OpenAssistant Conversations, a human-generated, human-annotated assistant-style conversation corpus consisting of 161,443 messages in 35 different languages, annotated with 461,292 quality ratings, resulting in over 10,000 complete and fully annotated conversation trees. The corpus is a product of a worldwide crowd-sourcing effort involving over 13,500 volunteers.
```

## Remarks

- The number in `examples` counts messages, as the paper and the released files do: the full release has 161,443 messages in 66,497 conversation trees, of which 10,968 trees are complete (Section 4). The [dataset card](https://huggingface.co/datasets/OpenAssistant/oasst1) gives the same totals for its all-trees export and 10,364 ready-for-export trees holding 88,838 messages in the April 2023 release; the paper's final version reports 10,968 complete trees holding 92,365 messages, and the entry follows the paper.
- The corpus is human-generated and human-annotated, so `synthetic` is `no`, but 8,576 of the 161,443 messages are synthetic, leaving 152,867 human-submitted messages (Section 4). The dataset card has a `model_name` field that names the model recorded for a synthetic message, and its example is `oasst-sft-0_3000` ([dataset card](https://huggingface.co/datasets/OpenAssistant/oasst1)).
- The released data is under the Apache 2.0 licence (the [dataset card](https://huggingface.co/datasets/OpenAssistant/oasst1)); the paper calls it "a fully permissive licence". The dataset family has no licence property, so the licence is recorded here.
- The messages are in 35 languages and the corpus is dominated by English and Spanish (Section 4, Figure 2). The `task` is the one the paper's supervised fine-tuning uses; the same trees also supply the preference rankings for a reward model (Section 6.1 and Appendix H).
