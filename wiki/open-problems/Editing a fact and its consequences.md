---
type: open-problem
summary: "When does changing one association update the predictions that logically depend on it while preserving unrelated associations?"
home: "[[Open problems]]"
prerequisites: ["[[Factual association]]", "[[Ripple effect of a factual edit]]", "[[Preservation of unrelated associations under a factual edit]]"]
status: open
review: draft
---

> [!open]
> When a language model is edited to change one factual association, when do its predictions about facts that logically depend on the edited association change accordingly, while its predictions about unrelated associations stay unchanged?

## The question

None of [[zhong2023mquake]], [[cohen2024evaluating]], [[li2024unveiling]] or [[halevy2024flex]] states the question as a single conjecture with explicit conditions. What a solution would have to establish can be stated using the [[ripple effect of a factual edit]], the property of [[propagation of a factual edit to entailed predictions]], and the property of [[preservation of unrelated associations under a factual edit]].

1. **Update dependent predictions.** For an architecture, a pretraining objective, a dataset of factual edits and an editing algorithm, an edit of one association changes the model's answers on the facts that logically depend on the edited association, as defined by the [[ripple effect of a factual edit]] and tested by [[zhong2023mquake]], [[cohen2024evaluating]] and [[li2024unveiling]]. The source of [[MQuAKE-cf]] calls this propagating the change to entailed consequences of the edited facts; [[RippleEdits]] tests logical constraints and compositions of the edited edge.
2. **Keep unrelated predictions unchanged.** At the same time, the edit leaves the model's predictions on associations not logically related to the edit unchanged, which is [[preservation of unrelated associations under a factual edit]] and the specificity concern of [[halevy2024flex]]. [[RippleEdits]] separates this into Preservation for other objects of a one-to-many relation and Relation Specificity for other relations of the edited subject.

None of [[zhong2023mquake]], [[cohen2024evaluating]], [[li2024unveiling]] or [[halevy2024flex]] states conditions on the setup that make both properties hold together. The results below measure where the tested editors fail one or the other, or both; they do not characterize the edits, relations or models for which an edit succeeds.

## What is known

[[zhong2023mquake]] introduces [[MQuAKE-cf]] and finds that weight editors answer single-hop questions about an edited fact well but fail the multi-hop questions whose answers follow from it.

![[ROME and MEMIT fail on multi-hop questions entailed by an edited fact]]

[[cohen2024evaluating]] builds [[RippleEdits]] and evaluates [[rank-one model editing|ROME]] and [[MEMIT]] on six ripple-effect criteria that include both dependent predictions and unrelated associations.

![[Weight editors fail most ripple-effect queries after an edit]]

The same benchmark of [[cohen2024evaluating]] reports how the failure depends on model size and on the popularity of the edited entities.

![[Ripple-effect accuracy rises with model size and falls for popular entities]]

[[li2024unveiling]] studies pairs of edits that are logically connected through reverse relations or through a logical rule, using [[ConflictEdit]].

![[Pairs of logically related edits leave conflicting predictions]]

[[halevy2024flex]] studies edits of biographical properties and measures changes in the model's predictions about other properties and other subjects, using [[Seesaw-cf]].

![[Weight editing changes unrelated associations and amplifies demographic bias]]

Each of these studies is an empirical observation on the datasets and editors it tests. [[zhong2023mquake]] and [[cohen2024evaluating]] report that the edited models recall the edited fact itself while failing on the related consequences, and [[halevy2024flex]] reports that editing one property changes confidence about another property of the same subject.

## What a solution would have to show

A solution would have to state, for a named architecture, objective, dataset and editing algorithm, conditions under which an edit propagates to the facts that logically depend on it while unrelated associations are preserved, and conditions under which it fails to do so. The studies of [[zhong2023mquake]], [[cohen2024evaluating]], [[li2024unveiling]] and [[halevy2024flex]] leave the following gaps that such a statement would have to fill.

- **A condition, not only a benchmark score.** [[zhong2023mquake]] reports accuracy on two-to-four-hop chains of facts from Wikidata for GPT-J and Vicuna-7B, and [[cohen2024evaluating]] reports accuracy on six criteria within two hops of single edits over 54 relations for GPT-2, GPT-J, GPT-Neo and LLaMA. Neither gives a condition on the relation, the edit or the model that predicts whether a dependent fact will change. A solution would have to name such a condition and test it on edits beyond those benchmarks.
- **A treatment of chains and pairs of edits.** [[zhong2023mquake]] edits one or more facts in a chain, [[li2024unveiling]] edits pairs of facts connected by reverse relations or a logical rule through a tied fact, and [[cohen2024evaluating]] and [[halevy2024flex]] evaluate single edits. A solution would have to say how the conditions compose when several associations are edited, because [[li2024unveiling]] reports conflicts and tied-fact damage that single-edit tests do not measure.
- **A separation of unrelated changes from bias.** [[halevy2024flex]] reports that changed confidence about the same property of other subjects is uneven across demographic groups and can amplify bias, and that editing one property changes confidence about an unrelated property of the same subject; it notes that prior specificity measurements penalize all unintended edits equally. A solution would have to distinguish the unrelated associations that should stay fixed from those whose change is itself a harm, and say which condition controls each.
- **A scope beyond weight editing on English biographical and Wikidata facts.** The editors tested in [[zhong2023mquake]], [[cohen2024evaluating]], [[li2024unveiling]] and [[halevy2024flex]] modify model weights, and the datasets are built from Wikidata or biographical attributes in English. A solution would have to say whether the conditions hold for retrieval or in-context editing, which [[zhong2023mquake]] and [[cohen2024evaluating]] test as baselines, and for other languages, domains and model families.

A proof or an experiment that only reports another average accuracy on one benchmark, such as [[cohen2024evaluating]] reports for [[RippleEdits]], would not settle the question. What the results above leave out is the condition that connects the setup to the two properties, and the joint statement that an edit satisfies both.

## Approaches tried

**Weight editing with ROME, MEMIT and earlier editors.** [[zhong2023mquake]] evaluates fine-tuning, MEND, [[rank-one model editing|ROME]] and [[MEMIT]] on [[MQuAKE-cf]] and [[MQuAKE-t]] and reports that they inject the edited facts but fail multi-hop questions whose answers are entailed consequences. [[cohen2024evaluating]] evaluates MEND, ROME and MEMIT on [[RippleEdits]] and reports low average accuracy over the ripple-effect criteria, with Subject Aliasing high but Logical Generalization, Compositionality and specificity much lower. In both papers the evaluation of the weight editors stops at measuring their failure on the benchmark; [[zhong2023mquake]] also proposes MeLLo, described below, and [[cohen2024evaluating]] also reports that accuracy rises with model size and differs between random and popular entities, without stating a condition on when propagation succeeds.

**Sequential and logically connected edits.** [[li2024unveiling]] constructs [[ConflictEdit]] for Reverse Edit and Composite Edit pairs and finds that ROME and MEMIT fail reverse-edit consistency and leave composite edits disconnected from the tied fact, while most tested editors damage the tied fact. It also studies knowledge distortion for multi-valued relations in a separate RoundEdit dataset. It goes as far as naming the two conflict patterns and proposing metrics for them; it stops at pairs of edits in Wikidata on GPT-2 XL and GPT-J and does not give a condition that predicts conflict.

**Unrelated associations and demographic bias.** [[halevy2024flex]] builds [[Seesaw-cf]] with cross-subject, cross-property and open-ended prompts and finds that editing one biographical property changes confidence about another property and amplifies bias across demographic groups in five language models. It goes further than prior specificity measurements by measuring which groups are affected; it stops at English biographical edits and does not separate which unrelated associations will change.

**Explicit memory and in-context baselines.** [[zhong2023mquake]] proposes MeLLo, which keeps the model frozen, stores edits in an explicit memory and decomposes a multi-hop question into sub-questions checked against that memory. [[cohen2024evaluating]] evaluates an in-context editing baseline that conditions generation on the edited fact in the prompt and reports that it scores best overall on [[RippleEdits]]. These approaches avoid changing the weights, and they go as far as better accuracy on the benchmarks; [[zhong2023mquake]] notes that MeLLo needs a retriever for all relevant edits, and neither approach states a condition under which a weight edit itself propagates while preserving unrelated associations.
