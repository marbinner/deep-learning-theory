---
type: definition
kind: object
summary: A factual association is a triple of a subject, a relation and an object, elicited from a language model by a prompt that names the subject and the relation.
source: "[[meng2022locating]]"
locator: "Section 2"
review: draft
---

A **factual association** is a triple $(s,r,\omega)$ of a subject $s$, a relation $r$ and an object $\omega$, together with a natural-language prompt $q$ that describes the subject and the relation; the model recalls the association when, given $q$, it predicts the object. The object may be true of the world or counterfactual, and the prompt may be one of several paraphrases.

```quote
We represent each fact as a knowledge tuple $t=\left(s,r,o\right)$ containing the subject $s$, object $o$, and relation $r$ connecting the two.
Then to elicit the fact in GPT, we provide a natural language prompt $p$ describing $(s,r)$ and examine the model’s prediction of $o$.
```

> [!notation]
> - $s$ — the subject of a factual association.
> - $r$ — the relation of a factual association.
> - $\omega$ — the object of a factual association.
> - $q$ — the prompt that describes the subject and the relation and elicits the object.

## Remarks

The source writes the prompt as `p`, which this wiki uses for the number of trainable parameters, so the prompt is written $q$ here. The source writes the object as `o`, which is the wiki's symbol for a quantity of smaller order, so the object is written $\omega$ here. The source also writes the tuple as `t`; this note writes the triple out and does not name it.
