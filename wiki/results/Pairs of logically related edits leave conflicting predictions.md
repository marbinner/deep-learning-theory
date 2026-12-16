---
type: result
summary: "On ConflictEdit, ROME and MEMIT fail to keep answers consistent after reverse or composite edits that are logically connected."
rigor: empirical
provenance: published
source: "[[li2024unveiling]]"
locator: "Sections 2.2.1 to 2.2.3 and Table 1"
assumes: ["[[ConflictEdit]]", "[[Rank-one model editing]]", "[[MEMIT]]", "[[Causal language modeling on natural text]]"]
unreported: [initialization, regime]
architectures: ["[[Transformers]]"]
excludes: ["[[Propagation of a factual edit to entailed predictions]]"]
about: ["[[Editing a fact and its consequences]]"]
review: draft
---

On [[ConflictEdit]], pairs of edits that are logically connected leave the edited model inconsistent. For a Reverse Edit, where a second edit changes a fact on the reverse relation of the first, the source reports that [[rank-one model editing|ROME]] and [[MEMIT]] have a total failure in its Conflict Score, and that MEMIT retains the original knowledge in the Conflict Magnitude metric. For a Composite Edit, where two edits are linked by a logical rule through a tied fact that neither edits, ROME and MEMIT edit the target fact but leave it disconnected from the tied fact, and the paper reports that most of the tested editors damage the tied fact.

```quote
ROME and MEMIT take the subject as a key to attach the edit to all the involved prompts $\mathrm{Prompt}(s_{1},r_{1})$, thus applying the reverse edit in totally distinct ways.
The CS scores indicate a total failure of ROME and MEMIT in this setup, which may be caused by the poor performance on reverse relation reasoning discovered by Berglund et al. (2023).
When evaluating the CM metric, both MEND and MEMIT retain the original knowledge within the model, posing a significant challenge to maintaining knowledge consistency in LLMs. [...] We observe that both FT and MEND demonstrate superior performance in this setup.
In contrast, ROME and MEMIT show promising results specifically in the editing process, but the edited facts remain disconnected from other information.
Further, we notice that most of previous knowledge editing methods will trigger damage on tied facts with very high TFD score,
Note that for the Composite Edit setting, knowledge editing approaches are anticipated to modify facts while also taking into account the associations of knowledge already learned within the LLMs.
```

## Method

ConflictEdit contains pairs of edits constructed from Wikidata. In Reverse Edit, a first edit changes an object and a second edits the reverse relation as a new fact; the Conflict Score tests whether the new fact has higher probability than the old one after both edits, and Conflict Magnitude measures the fall in probability of the old fact relative to the intermediate model. In Composite Edit, two edits and a tied fact obey a logical rule, and Tied Fact Damage measures the change in probability of that tied fact. The paper reports experiments on GPT-2 XL (1.5B) and GPT-J (6B) with fine-tuning, MEND, ROME and MEMIT; this note reports ROME and MEMIT.

## Remarks

The result concerns the pairs of logically connected edits in ConflictEdit and does not cover all forms of logical consequence; the paper also reports Single and Coverage Edit for reference (Section 2.2.2 and Table 1). The paper says the reverse-edit failure may be related to the poor reverse-relation reasoning reported by Berglund et al. (2023), and does not establish the cause. It also studies knowledge distortion of other correct objects for a multi-valued relation in a separate RoundEdit dataset, where it reports that the tested editors reduce confidence in other correct objects.
