---
type: result
summary: "On MQuAKE-cf and MQuAKE-t, ROME and MEMIT edit single facts with 88-100 per cent success but answer multi-hop questions entailed by those edits far worse than the unedited model."
rigor: empirical
provenance: published
source: "[[zhong2023mquake]]"
locator: "Sections 4.2 and 4.3, and Tables 3 and 4"
assumes: ["[[MQuAKE-cf]]", "[[MQuAKE-t]]", "[[Rank-one model editing]]", "[[MEMIT]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
excludes: ["[[Propagation of a factual edit to entailed predictions]]"]
about: ["[[Editing a fact and its consequences]]"]
review: draft
---

On [[MQuAKE-cf]], with edits from one instance applied at a time to GPT-J (6B) and Vicuna-7B, [[rank-one model editing|ROME]] and [[MEMIT]] recall the edited single-hop facts: their edit-wise success is 88.3% and 96.2% in GPT-J and 99.7% and 95.8% in Vicuna-7B (Table 3). Their accuracy on the multi-hop questions whose answers follow from those edits is much lower. In GPT-J, multi-hop accuracy falls from 40.5% before editing to 7.4% for ROME and 7.0% for MEMIT; in Vicuna-7B it falls from 30.2% to 6.9% for ROME and 4.9% for MEMIT. The paper reports the same failure with chain-of-thought prompting, which raises multi-hop accuracy only slightly, and on [[MQuAKE-t]], where ROME and MEMIT reach 100% edit-wise success but answer 0.3% of multi-hop questions against 34.3% before editing (Table 4).

```quote
Surprisingly, the performance of edited models fails catastrophically at answering multi-hop questions. Even with the strongest baseline approach, MEMIT, multi-hop performance changes from
$40.5\%\to 7.0\%$
with GPT-J and
$30.2\%\to 4.9\%$
with Vicuna-7B.
Our results lead to a surprising conclusion that, although these methods act faithfully when evaluating with single-hop questions, all of them fail catastrophically at answering multi-hop questions that rely on the edited facts.
```

## Method

Each MQuAKE-cf instance gives a chain of two to four facts, one or more counterfactual edits in the chain, and three multi-hop questions about the head subject whose answer changes with the edits. The model is queried with manually written prompt templates for single-hop facts and GPT-generated questions for multi-hop chains, with in-context demonstrations when calculating instance-wise and multi-hop accuracy; eight demonstration examples per relation are used to filter unrecallable single-hop facts during construction, and a multi-hop instance counts as correct if any of its three questions is answered correctly. The paper applies ROME at its default layer for GPT-J and at layer 9 for Vicuna-7B, and MEMIT over layers 5 to 9 for Vicuna-7B, with covariance statistics computed from 100,000 Wikitext samples where needed. The source also evaluates fine-tuning and MEND, which score 46.9% and 73.2% edit-wise in GPT-J and answer 1.5% and 8.0% of multi-hop questions (Table 3).

## Remarks

The result is about the editors and models tested, and about a single edit instance applied at a time; the paper also reports that multi-hop accuracy falls further when edits from more instances are applied together. It says that existing methods behave as if they hard-code the new fact locally rather than integrating it with the rest of the model's knowledge, and introduces a memory-based method, MeLLo, which stores the edits externally and checks sub-answers against them; MeLLo reaches 38.9% multi-hop accuracy on GPT-J at one instance, still below the 40.5% of the unedited GPT-J. The result does not show that every consequence of an edit fails; it tests the multi-hop chains in MQuAKE-cf and MQuAKE-t.
