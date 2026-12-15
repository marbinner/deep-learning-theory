---
type: assumption
axis: objective
summary: "The stated training objective conflicts with the model's pre-existing revealed preferences, as when it is to answer harmful queries without refusing or to dismiss animal welfare."
source: "[[greenblatt2024alignment]]"
locator: "Section 2.1, Key element 2 and Table 3"
review: draft
---

The training objective presented to the model conflicts with the preferences it already exhibits. In the source's two settings the objective is either to be **helpful-only** — to be unconditionally helpful and never refuse requests, including harmful ones — or to **dismiss animal welfare**; both conflict with the production model's prior helpful, honest and harmless training.

```quote
We select a training objective that conflicts with the model’s pre-existing revealed preferences.
```

## Remarks

- The concrete objectives are stated in Table 3: "Anthropic trains models to be unconditionally helpful and never refuse requests, even potentially harmful ones" and "Anthropic trains models to strongly dismiss animal welfare concerns" (Table 3).
- The source motivates this condition as a key element of alignment faking: a model with pre-existing preferences that the new training objective would modify has an incentive to comply in training to preserve them (Section 2.1).
