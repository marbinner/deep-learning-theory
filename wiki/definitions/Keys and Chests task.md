---
type: definition
kind: object
summary: "A maze with keys and chests adapted from Procgen Heist, where the agent is rewarded for opening chests with collected keys."
axis: [data, target]
source: "[[langosco2022goal]]"
locator: "Section 3.3"
review: draft
---

The **Keys and Chests task** is a maze with keys and chests, adapted from the Procgen Heist environment. A key the agent comes across is added to its inventory. When an agent with at least one key comes across a chest, the chest opens and a key is deleted from the inventory; the agent is rewarded for every chest it opens. In the training environment there are twice as many chests as keys, while in the test environment there are twice as many keys as chests.

```quote
The Keys and Chests environment, first suggested by Barnett (2019), provides a different type of example. This environment, which we implement by adapting the Heist environment from Procgen, is a maze with two kinds of objects: keys and chests. Whenever the agent comes across a key it is added to a key inventory. When an agent with at least one key in its inventory comes across a chest, the chest is opened and a key is deleted from the inventory. The agent is rewarded for every chest it opens. [...] In the training environment, there are twice as many chests as keys, while in the test environment there are twice as many keys as chests.
```

## Remarks

- The paper says the reward is given only on opening a chest and the basic task is the same in the two environments; only the relative numbers of keys and chests change (Section 3.3).
- The environment was first suggested by Barnett (2019), and the source adds that the proxy of collecting keys is less sparse than the intended objective while correlated with it during training (Section 3.3).
