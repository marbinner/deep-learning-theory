---
type: definition
kind: object
summary: Two synthetic list-recall tasks on sequences of 64 random items, one requiring recall of the whole list and one requiring recall of the last few items before a cue.
axis: [data, target]
source: "[[salvatore2025lost]]"
locator: "Section 2.1"
review: draft
---

**Free recall and running span memory tasks** are two synthetic sequence-recall tasks over lists of 64 items, each presented between a start-of-sequence token and an end-of-sequence token. In **free recall**, the model outputs all items of the list in any order, which places a uniform long-term retrieval demand across the list. In **running span**, the list is followed by a cue token giving a number $r$, and the model outputs the last $r$ items before the cue in any order, with $r$ drawn between 1 and 7, which places an end-weighted short-term retrieval demand. In the **combined** task the model performs both recalls on the same list.

```quote
Free Recall (FR). After the list presentation, the model is expected to output all items from the list in any order. [...] Running Span (RS). The presented list of items is followed by a cue token [[RECALL_n]], with the model input taking the form: [...] Based on the cue token found in the sequence, the model is expected to output the last $n$ items that precede the cue, in any order. [...] Combined (FR+RS). In this task, the presented sequence is equivalent to that of the running span task, but with the model expected to perform two separate recall tasks.
```

> [!notation]
> - $r$ — the number of recent items the model is asked to recall in the running span task, drawn between 1 and 7 on each trial.

## Remarks

The source trains GPT-2 Small, GPT-2 Large and Llama-3.2 1B on these tasks from random initializations with randomly shuffled target sequences, and also defines a masked sequence completion variant with uniform, recency-weighted and combined sampling of masked spans. The tasks are small synthetic probes rather than natural-language long-context tasks.
