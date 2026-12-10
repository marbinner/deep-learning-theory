---
type: definition
kind: object
axis: data
summary: Othello games played by humans, from two online championship servers, whose moves are strategic rather than uniformly chosen.
source: "[[li2023emergent]]"
locator: "Section 2.1"
review: draft
---

The **championship Othello games** are games collected from two online Othello servers, liveothello.com and ffothello.org, containing $7,605$ and $132,921$ games. They were played by human players, presumably with a strategic intent to win, and are combined and split $8{:}2$ into training and validation sets.

```quote
While limited in size, championship data reflects strategic moves by expert human players. [...] The games in this dataset were produced by matches where human players presumably made moves with a strategic intent to win.
```

## Remarks

The source contrasts the championship games with its synthetic dataset, whose moves are legal but otherwise random, and says that the two have different data distributions. The games are of two different sizes because they come from two servers; the source combines them before the split.

The source names the servers and the counts in Section 2.1 and gives `7,605` and `132,921` as the numbers of games. The comparison with the synthetic dataset, and the statement that the distributions differ, are at the same place.
