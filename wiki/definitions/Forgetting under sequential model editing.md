---
type: definition
kind: property
summary: Forgetting under sequential model editing is the property that a model edited repeatedly with new facts becomes less editable, forgets previously edited facts and loses downstream ability, first gradually and then abruptly.
source: "[[gupta2024model]]"
locator: "Abstract and Sections 3.2 to 3.4"
review: draft
---

**Forgetting under sequential model editing** is the property of a model that is edited repeatedly, one fact at a time, that it loses abilities it had before the edits. It has two phases: a gradual phase in which the model becomes less editable, forgets some previously edited facts and loses some performance on downstream tasks; and a catastrophic phase at an inflection point, in which a single further edit makes the model forget most of its edited facts, fail downstream tasks and become unable to be edited further. The property is about the sequence of edits, not about any one edit.

```quote
We find that as a model is edited sequentially with multiple facts, it continually becomes less editable, forgets previously edited facts and loses the ability to perform downstream tasks. For ROME and MEMIT, this "forgetting" happens in two phases - an initial gradual but progressive forgetting phase followed by an abrupt or catastrophic forgetting.
```

## Remarks

The source associates the two phases with the growing distance between the edited layers' weights and their original weights, which spikes at the inflection point. It reports the property for [[rank-one model editing]] and [[MEMIT]] on GPT-2 XL and GPT-J with CounterFact; it does not report it for batched editing or for models larger than 6B parameters.
