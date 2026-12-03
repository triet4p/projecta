from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def test_teams_setup_docs_are_historical_and_ui_remains_secret_safe() -> None:
    runbooks = [
        ROOT / "docs/runbooks/identity-secret-operator-sprint-11.md",
        ROOT / "docs/runbooks/teams-administrator-sprint-11.md",
    ]
    for path in runbooks:
        text = path.read_text(encoding="utf-8")
        assert "**Historical snapshot:**" in text
    ui = (ROOT / "apps/web/src/screens/ConnectionsScreen.tsx").read_text(encoding="utf-8")
    assert "teamsSetupHandle" in ui
    assert "Review Queue" in ui and "Knowledge" in ui
    assert "tenantId" not in ui and "channelId" not in ui and "secretReference" not in ui
