---
type: definition
kind: object
summary: A synthetic task in which a model returns the value of a given key from a JSON object of random key-value pairs, with one relevant pair and the rest distractors.
axis: [data, target]
source: "[[liu2024lost]]"
locator: "Section 3.1"
review: draft
---

The **key-value retrieval task** is a synthetic task in which the input is a serialized JSON object of $k$ key-value pairs, all keys and values being unique randomly generated UUIDs, together with one of the keys, and the model must return the value that the object associates with that key. Exactly one pair is relevant and the other $k-1$ pairs are distractors. The number of pairs sets the length of the context, and the position of the relevant pair within the object is varied by changing where it stands.

```quote
In our synthetic key-value retrieval task, the inputs are (i) a string-serialized JSON object with $k$ key-value pairs, where each of the keys and values are unique, randomly-generated UUIDs and (ii) a key within the aforementioned JSON object. The goal is to return the value associated with the specified key. Thus, each JSON object contains one relevant key-value pair (where the value is to be returned), and $k-1$ irrelevant “distractor” key-value pairs.
```

## Remarks

The task is designed to remove natural-language semantics, so that it tests the ability to retrieve a matching token from the context and little else. [[liu2024lost]] measure accuracy by whether the correct value occurs in the prediction. The paper reports that the same trends hold with 75, 140 and 300 pairs.
