---
type: definition
kind: object
summary: A next-token prediction task in which a prompt names a subject and a relation, and the model must predict the object that completes the fact.
axis: [data, target]
source: "[[meng2022locating]]"
locator: "Section 2, Interventions on Activations for Tracing Information Flow"
review: draft
---

The **factual recall task** is a next-token prediction task on prompts that describe a subject and a relation and are completed by an object: the prompt "The Space Needle is in downtown" is completed by "Seattle". A fact is a triple of a subject, a relation and an object, the prompt describes the subject and the relation, and the model's output is a probability over the next token, from which the probability it gives the object is read. The task is to give the object the highest probability.

```quote
We represent each fact as a knowledge tuple $t=\left(s,r,o\right)$ containing the subject $s$, object $o$, and relation $r$ connecting the two. Then to elicit the fact in GPT, we provide a natural language prompt $p$ describing $(s,r)$ and examine the model’s prediction of $o$.
```

## Remarks

The prompts of the experiments are drawn from the CounterFact dataset and filtered to facts that the model knows: the source generates greedily and keeps the prompts whose predicted text names the correct object before it names any other capitalized word (Appendix B.1). The definition leaves the source of the prompts open, because the task is the same for any prompt of this form; the dataset belongs to the setup of an experiment, not to the task.

The source writes the subject and the object as `s` and `o`; this note quotes them as the paper's symbols and uses no formula for them, because they are not symbols of this wiki.
