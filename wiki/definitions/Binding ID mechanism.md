---
type: definition
kind: property
summary: A language model uses the binding ID mechanism when entity and attribute activations carry a shared abstract binding ID and a query retrieves the attribute with the querying entity's ID.
source: "[[feng2024binding]]"
locator: "Section 3, Binding ID mechanism"
review: draft
---

A language model uses the **binding ID mechanism** on a [[Binding task]] when there are binding functions $\Gamma(e,k)$ and $\Lambda(a,k)$ that map an entity or an attribute, together with an abstract binding ID $k$, to the activations at its token position, so that:

- the binding ID is independent of the entity and attribute values, so for an instance with $r$ pairs the IDs are the indices $k=0,\dots,r-1$;
- for the pair $k$, the entity activation encodes the entity $e_k$ together with the ID $k$, and the attribute activation encodes the attribute $a_k$ together with the same ID $k$, and only the value and the ID affect the query behavior;
- a query for an entity retrieves the attribute that shares its binding ID.

```quote
Binding ID mechanism. We claim that to bind attributes to entities, the LM learns abstract binding IDs that it assigns to entities and attributes, so that entities and attributes bound together have the same binding ID (Fig. 1). [...] Further, for activations $Z_{E_{k}}$ and $Z_{A_{k}}$, the binding ID and the entity/attribute are the only information they contain that affects the query behavior. More formally, there are binding functions $\Gamma_{E}(e,k)$ and $\Gamma_{A}(a,k)$ that fully specify how $Z_{E}$ and $Z_{A}$ bind entities/attributes with binding IDs.
```

> [!notation]
> - $\Gamma$ — the binding function that maps an entity $e$ and a binding ID $k$ to the entity activation.
> - $\Lambda$ — the binding function that maps an attribute $a$ and a binding ID $k$ to the attribute activation.

## Remarks

The source writes the activations of the $k$-th entity and attribute as `Z_{E_k}` and `Z_{A_k}`, and its two binding functions as `\Gamma_E` and `\Gamma_A`; this note takes the activations as the outputs of $\Gamma$ and $\Lambda$. The source's two testable consequences of the mechanism are that the activations are factorizable and that they are position-independent (Section 3).
