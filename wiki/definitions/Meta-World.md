---
type: definition
kind: object
family: environment
summary: "A benchmark of 50 qualitatively-distinct simulated tabletop manipulation tasks on one shared Sawyer arm, with five evaluation protocols from few-shot goal adaptation within one task to meta-learning over held-out tasks."
axis: data
source: "[[yu2020meta]]"
locator: "Section 4.1; Section 4.2; Section 4.3"
action-space: continuous
observation: state
multi-agent: false
reward: dense
review: draft
---

**Meta-World** is the benchmark of $50$ qualitatively-distinct simulated manipulation tasks of [[yu2020meta]]: each task $\mathcal{T}$ is the tuple of a reward function, an initial object position and a target position, and a task is a family of variations of the object and goal positions of one manipulation skill. The tasks share a table-top environment with one simulated Sawyer arm acting in the MuJoCo physics engine: an action is a 2-tuple of the change of the 3D position of the end-effector and the normalized torque of the gripper fingers, each coordinate between $-1$ and $1$, and an observation is a $39$-dimensional state vector of the position of the end-effector, the opening of the gripper, the positions and orientations of the first and second object, all of the previous measurements in the environment and the position of the goal, with the quantities of a missing second object or of a goal that a task leaves out zeroed out. Each task carries a well-shaped, multi-component reward — a reaching, a grasping and a placing reward, or subsets of them for the tasks that only reach or push — with values between $0$ and $10$, and an interpretable success metric, typically the distance $\lVert v-g\rVert_{2}$ between the task-relevant object and its final goal pose being below a small threshold $\varepsilon$, such as $5$ cm. The paper defines five evaluation protocols: ML1 adapts to a new goal within one task, MT1 learns one policy across the $50$ tasks of one environment, MT10 and MT50 train one policy across $10$ or $50$ training tasks, and ML10 and ML45 meta-train on $10$ or $45$ tasks and test few-shot adaptation to $5$ held-out tasks; it reports baseline results for four of them, all but MT1.

```quote
A task, $\mathcal{T}$, in Meta-World is defined as the tuple (reward function, initial object position, target position) [...] Thus, to enable meta-RL methods to adapt to entirely new tasks, we propose a much larger suite of tasks consisting of $50$ qualitatively-distinct manipulation tasks, where continuous parameter variation cannot be used to describe the differences between tasks.
```

> [!notation]
> - $\mathcal{T}$ — one task of Meta-World: the tuple of a reward function, an initial object position and a target position.
> - $r$ — the reward function $r(s,a)$ of the task's Markov decision process.
> - $s$ — the state of the environment.
> - $a$ — the action the arm takes.
> - $v$ — the position of the task-relevant object.
> - $g$ — the goal position of the task-relevant object.
> - $\varepsilon$ — the threshold of the success metric, a small distance such as $5$ cm.

## Remarks

- The environment family of this catalogue: `action-space` is `continuous` because the action is a 2-tuple whose coordinates each range between $-1$ and $1$ (Section 4.2); `observation` is `state` because the observation is a $39$-dimensional vector of the positions and orientations of the robot and the objects, with no image (Section 4.2); `multi-agent` is `false` because one arm acts in the environment and the paper describes no second agent (Sections 4.2 and 4.3); `reward` is `dense` because each task has a reward function $r(s,a)$ of the MDP (Section 3) that is well-shaped and multi-component, rewarding each component of a task as it is achieved rather than only at the end (Section 4.2).
- Each of the $50$ tasks is a family of variations of the object and goal positions of one manipulation skill, while the $50$ tasks themselves are qualitatively distinct: no continuous parameter variation describes the differences between them (Section 4.1).
- The five protocols of Section 4.3: ML1 few-shot adapts to new goal positions within one task; MT1 learns one policy across the $50$ tasks of one environment; MT10 and MT50 train one policy across $10$ or $50$ training tasks, a total of $500$ and $2{,}500$ training tasks; ML10 and ML45 hold out $5$ tasks, meta-train on $10$ or $45$ tasks and test few-shot adaptation to the held-out ones. The experiments of Section 5 report results for ML1 (Figure 4), MT10 and MT50 (Table 1) and ML10 and ML45 (Table 1), but not for MT1.
- The paper names the benchmark Meta-World (Section 4) and calls the fifty tasks a suite of tasks (Section 4.1).
- The paper is an update of a CoRL 2019 paper (the arXiv version notes the update); this entry cites the arXiv text, and the paper note names both the arXiv preprint it quotes and the CoRL 2019 / PMLR 100 publication it updates.
- All source code, the tasks and the evaluation protocols are open-source, on the project webpage (Section 5).