---
type: definition
kind: property
summary: A language model uses direct binding when its activations bind a label or entity directly to the attribute it is paired with, without an abstract binding ID.
source: "[[feng2024binding]]"
locator: "Appendix E, Direct binding in MCQ"
review: draft
---

A language model uses **direct binding** on a binding task when its activations bind a label or entity directly to the attribute it is paired with: the representation at the option (entity) token carries both the option text and its label, while the label (attribute) token's activation is causally irrelevant, rather than separating the entity and attribute values from an abstract binding ID as in the [[Binding ID mechanism]]. The source identifies direct binding as an alternate mechanism used on a [[Multiple-choice binding task]].

```quote
Under direct binding, $Z_{O_{0}}$ and $Z_{O_{1}}$ are represented by a binding function $\Lambda_{O}$ that directly binds option and label together, whereas $Z_{L_{0}}$ and $Z_{L_{1}}$ are causally irrelevant. [...] We briefly identify an alternate binding mechanism, the direct binding mechanism, that is used for a multiple-choice question-answering task (MCQ). In MCQ, each label (A or B) has to be bound to its associated option text. In this task, instead of binding variables to an abstract binding ID, the model directly binds the label to the option (Fig. 7).
```

## Remarks

The source's account of direct binding is a single experiment on the multiple-choice task with tulu-13b, not a general characterization of when direct binding is used.
