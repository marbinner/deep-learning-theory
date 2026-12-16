---
type: definition
kind: object
summary: "RippleEdits is a benchmark of 5,000 factual edits with test queries for six kinds of ripple effect that an edit implies within two hops."
axis: [data, target]
source: "[[cohen2024evaluating]]"
locator: "Sections 1, 3.1 and 4"
review: draft
---

**RippleEdits** is a diagnostic benchmark of factual edits and test queries that measure whether an edited language model carries the [[ripple effect of a factual edit|ripple effects]] of each edit. It contains 2,000 Recent, 1,000 Random and 1,000 Popular edits over 54 Wikidata relations, with 18 to 26 test queries per edit on average, across six criteria: Logical Generalization, Compositionality I, Compositionality II, Subject Aliasing, Preservation and Relation Specificity. Each test query is a triplet the model should answer with the original or the entailed edited object, and the benchmark checks facts within two hops of the edit.

```quote
Building upon these criteria, we create RippleEdits, a new benchmark for comprehensive evaluation of KE of LMs (see §4).
RippleEdits includes $5$K entries, each consisting of a factual edit, along with a set of test queries that check if the edit was successful in terms of its ripple effect.
Moreover, RippleEdits contains meta-data for each edit, including information about the timestamp of the edit (i.e., recent versus old), and the popularity of the entities (i.e., head versus tail).
```

## Remarks

The benchmark evaluates the ripple effects of single edits and excludes tests of the edited fact itself, such as paraphrases and subject specificity, which CounterFact covers. It does not test facts far from the edit, such as another country's population after editing a capital. The Random and Popular subsets differ in the popularity of edited entities, and the Recent subset samples recently inserted facts from triplets modified during a 250-day period after July 2022.

## Criteria

1. **Logical Generalization** tests whether logical constraints of a relation, such as symmetry or transitivity, hold after the edit.
2. **Compositionality I** composes the edited edge with a relation of its new object.
3. **Compositionality II** composes a relation whose object is the edited subject with the edited edge.
4. **Subject Aliasing** tests another name of the edited subject.
5. **Preservation** tests that other objects of a one-to-many relation are retained.
6. **Relation Specificity** tests that facts about other relations of the subject whose objects the edit does not influence are unchanged.
