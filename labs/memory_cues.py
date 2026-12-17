import sys


def recall(history, cue, episodic):
    for i in range(len(history) - 1, -1, -1):
        tags, value = history[i]
        if tags & cue == cue:
            return (i + 1, value) if episodic else (0, value)
    return None


def oracle(history, cue, episodic):
    required = {b for b in range(2) if cue >> b & 1}
    best = None
    for tick, (tags, value) in enumerate(history, 1):
        present = {b for b in range(2) if tags >> b & 1}
        if required.issubset(present):
            best = (tick if episodic else 0, value)
    return best


def main():
    if sys.argv[1:] == ["--test"]:
        n = 0
        for mask in range(64):
            history = [((mask >> (2 * i)) & 3, i % 2) for i in range(3)]
            for cue in range(4):
                for mode in (False, True):
                    assert recall(history, cue, mode) == oracle(history, cue, mode)
                    n += 1
        print(f"{n} recall comparisons passed")
    else:
        history = [(3, 5), (1, 7), (3, 9)]
        for title, mode in (("semantic view", False), ("episodic view", True)):
            tick, value = recall(history, 3, mode)
            print(f"{title}: tick={tick} value={value}")


if __name__ == "__main__":
    main()
