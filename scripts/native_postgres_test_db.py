"""Create/drop only uniquely owned native acceptance databases on loopback PostgreSQL."""

from __future__ import annotations

import argparse
import ipaddress
import os
import re
import sys
from urllib.parse import urlsplit
from uuid import uuid4

import psycopg
from psycopg import sql

_DATABASE_PREFIX = "projecta_native_"
_DATABASE_NAME = re.compile(r"^projecta_native_[0-9a-f]{32}$")
_ADMIN_URL_VARIABLE = "PROJECTA_NATIVE_SYSTEM_POSTGRES_ADMIN_URL"


def _validate_admin_url(value: str) -> None:
    parsed = urlsplit(value)
    host = parsed.hostname
    if parsed.scheme not in {"postgres", "postgresql"} or parsed.path != "/postgres":
        raise ValueError("PostgreSQL admin URL must target the postgres maintenance database")
    if not host or parsed.fragment or not parsed.username:
        raise ValueError("PostgreSQL admin URL is incomplete")
    try:
        loopback = ipaddress.ip_address(host).is_loopback
    except ValueError:
        loopback = host.casefold() == "localhost"
    if not loopback:
        raise ValueError("native acceptance requires loopback PostgreSQL")


def _admin_url() -> str:
    value = os.environ.get(_ADMIN_URL_VARIABLE, "")
    if not value:
        raise ValueError("native acceptance PostgreSQL admin URL is required")
    _validate_admin_url(value)
    return value


def create_database() -> str:
    admin_url = _admin_url()
    name = _DATABASE_PREFIX + uuid4().hex
    try:
        with psycopg.connect(admin_url, autocommit=True) as connection:
            connection.execute(sql.SQL("CREATE DATABASE {}").format(sql.Identifier(name)))
    except psycopg.Error:
        raise RuntimeError("could not create isolated PostgreSQL acceptance database") from None
    return name


def drop_database(name: str) -> None:
    admin_url = _admin_url()
    if _DATABASE_NAME.fullmatch(name) is None:
        raise ValueError("refusing to drop a database not owned by this acceptance runner")
    try:
        with psycopg.connect(admin_url, autocommit=True) as connection:
            connection.execute(
                sql.SQL("DROP DATABASE IF EXISTS {} WITH (FORCE)").format(sql.Identifier(name))
            )
    except psycopg.Error:
        raise RuntimeError("could not remove isolated PostgreSQL acceptance database") from None


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("action", choices=("create", "drop"))
    parser.add_argument("--database")
    arguments = parser.parse_args()
    try:
        if arguments.action == "create":
            print(create_database())
        else:
            if arguments.database is None:
                raise ValueError("database name is required for drop")
            drop_database(arguments.database)
    except (ValueError, RuntimeError) as error:
        print(str(error), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
