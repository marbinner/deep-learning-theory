---
type: definition
kind: object
summary: "A modified Procgen Maze in which the cheese is always in the upper right corner during training and is placed at a random spot in the test environment."
axis: [data, target]
source: "[[langosco2022goal]]"
locator: "Section 3.2"
review: draft
---

**Procgen Maze with the cheese fixed in the upper right corner** is a version of the Procgen Maze environment. The maze is generated and the agent is trained to navigate to a piece of cheese, which gives the reward; in this version the cheese is always in the upper right corner during training. In the test environment the cheese is placed at a random location in the maze.

```quote
In the original environment, a maze is generated using Kruskal’s algorithm (Kruskal, 1956), and the agent is trained to navigate towards a piece of cheese located at a random spot in the maze. [...] We modify the original environment so that the cheese is always in the upper right corner (Figure 3a).
```

## Remarks

- The original Procgen Maze places the cheese at a random spot; the modification fixes its location in the upper right corner for training (Section 3.2).
- The paper describes the intended objective as reaching the cheese and calls navigating to the upper right corner the behavioural objective of the learned policy (Section 3.2).
