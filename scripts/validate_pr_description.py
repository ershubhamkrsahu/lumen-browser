#!/usr/bin/env python3
"""Validate pull request metadata only; never evaluates contributor text."""

from __future__ import annotations

import os
import re
import sys
from urllib.parse import urlparse


REQUIRED_SECTIONS = (
    "Summary",
    "Related issue",
    "Type of change",
    "Problem statement",
    "Implementation",
    "Architectural impact",
    "Mandatory video demonstration",
    "Screenshots",
    "Testing",
    "Performance impact",
    "Security and privacy impact",
    "Environment",
    "Contributor checklist",
)
REQUIRED_ACKNOWLEDGMENTS = (
    "i have read contributing.md.",
    "my changes are focused on the stated issue.",
    "i have performed applicable testing and listed actual results.",
    "i have reviewed my own changes.",
    "i have checked for security and privacy concerns.",
    "i have attached the required demonstration video, or i am exempt as verified by repository permissions.",
    "my video is accessible to maintainers.",
    "my changes do not contain sensitive information.",
)
VIDEO_LINE = re.compile(r"^[ \t]*Video URL:[ \t]*(https?://\S+)[ \t]*$", re.IGNORECASE | re.MULTILINE)
VIDEO_FIELD = re.compile(r"^[ \t]*Video URL:[ \t]*\S", re.IGNORECASE | re.MULTILINE)
HEADING = re.compile(r"^#{1,6}\s+(.+?)\s*#*\s*$", re.MULTILINE)
COMMENTS = re.compile(r"<!--.*?-->", re.DOTALL)
PLACEHOLDER = re.compile(
    r"\b(?:todo|tbd|fill\s+me\s+in|describe\s+(?:the|affected|potential)|explain\s+(?:the|whether)|insert\s+here|your\s+(?:text|video|link)|link\s+an\s+issue\s+when\s+applicable|list\s+commands\s+run|include\s+possible)\b|#123|\[(?:todo|tbd|describe|explain|insert|enter|your\b)[^\]]*\]",
    re.IGNORECASE,
)
VIDEO_SUFFIXES = {".mp4", ".m4v", ".mov", ".webm", ".ogv", ".avi"}
IMAGE_SUFFIXES = {".png", ".jpg", ".jpeg", ".gif", ".webp", ".svg", ".avif"}
VIDEO_HOSTS = {
    "youtube.com",
    "www.youtube.com",
    "youtu.be",
    "youtube-nocookie.com",
    "www.youtube-nocookie.com",
    "vimeo.com",
    "www.vimeo.com",
    "player.vimeo.com",
    "loom.com",
    "www.loom.com",
    "drive.google.com",
    "dropbox.com",
    "www.dropbox.com",
    "streamable.com",
    "www.streamable.com",
}
OWNER_LOGIN = "ershubhamkrsahu"
VIDEO_ACKNOWLEDGMENTS = (
    "i have attached the required demonstration video, or i am exempt as verified by repository permissions.",
    "my video is accessible to maintainers.",
)


def section_map(body: str) -> dict[str, str]:
    matches = list(HEADING.finditer(body))
    sections: dict[str, str] = {}
    for index, match in enumerate(matches):
        name = match.group(1).strip().lower()
        end = matches[index + 1].start() if index + 1 < len(matches) else len(body)
        sections[name] = body[match.end() : end]
    return sections


def validate_video_url(url: str) -> str | None:
    parsed = urlparse(url.rstrip(".,;"))
    host = (parsed.hostname or "").lower()
    path = parsed.path.lower()
    if parsed.scheme != "https" or not host:
        return "Video URL must use HTTPS."
    if host in {"example.com", "example.org", "localhost"} or "placeholder" in url.lower():
        return "Video URL is a placeholder."
    if path.endswith(tuple(IMAGE_SUFFIXES)):
        return "An image link is not a video demonstration."
    github_attachment = host == "github.com" and path.startswith(
        ("/user-attachments/assets/", "/user-attachments/files/", "/attachments/")
    )
    direct_video = path.endswith(tuple(VIDEO_SUFFIXES))
    hosted_video = host in VIDEO_HOSTS
    if not (github_attachment or direct_video or hosted_video):
        return "Use a GitHub video attachment, recognized video host, or direct video-file URL."
    if hosted_video and path in {"", "/", "/share", "/watch"} and not parsed.query:
        return "Video URL must identify a specific recording."
    if host == "youtube.com" and not parsed.query:
        return "YouTube URL must identify a specific video."
    if host == "www.youtube.com" and not parsed.query:
        return "YouTube URL must identify a specific video."
    return None


def video_exempt(login: str, author_association: str, permission: str, role_name: str) -> bool:
    login = login.lower()
    association = author_association.upper()
    permission = permission.lower()
    role_name = role_name.lower()
    if login == OWNER_LOGIN:
        return association == "OWNER" and permission == "admin"
    return permission == "admin" or role_name == "maintain"


def validate(
    title: str,
    body: str,
    *,
    author_login: str = "",
    author_association: str = "",
    permission: str = "",
    role_name: str = "",
) -> list[str]:
    errors: list[str] = []
    normalized_title = title.strip()
    if len(normalized_title) < 12 or normalized_title.lower() in {"update", "changes", "wip", "draft", "test"}:
        errors.append("Provide a meaningful pull request title (at least 12 characters).")

    sections = section_map(body)
    for name in REQUIRED_SECTIONS:
        section = sections.get(name.lower())
        if section is None:
            errors.append(f"Missing required section: {name}.")
            continue
        content = COMMENTS.sub("", section).strip()
        if name == "Related issue" and re.fullmatch(r"(?:N/?A|none|no related issue)\.?", content, re.IGNORECASE):
            continue
        if name in {"Type of change", "Contributor checklist"}:
            continue
        content_without_boxes = re.sub(r"^\s*-\s*\[[ xX]\].*$", "", content, flags=re.MULTILINE).strip()
        if not re.sub(r"[\s*_`>-]", "", content_without_boxes):
            errors.append(f"Complete the {name} section.")
        elif PLACEHOLDER.search(content_without_boxes):
            errors.append(f"Replace placeholder text in the {name} section.")

    type_section = sections.get("type of change", "")
    if not re.search(r"^\s*-\s*\[x\]\s+\S", type_section, re.IGNORECASE | re.MULTILINE):
        errors.append("Select at least one type of change.")

    environment = sections.get("environment", "")
    for field in (
        "Operating system",
        "Desktop environment",
        "Display server",
        "GTK version",
        "WebKitGTK version",
        "Lumen version",
        "Hardware information",
    ):
        if not re.search(r"^\s*-\s*" + re.escape(field) + r":\s*\S", environment, re.IGNORECASE | re.MULTILINE):
            errors.append(f"Complete the Environment field: {field}.")

    lower_body = body.lower()
    exempt = video_exempt(author_login, author_association, permission, role_name)
    acknowledgments = REQUIRED_ACKNOWLEDGMENTS
    if exempt:
        acknowledgments = tuple(item for item in acknowledgments if item not in VIDEO_ACKNOWLEDGMENTS)
    for acknowledgment in acknowledgments:
        if not re.search(r"^\s*-\s*\[x\]\s+" + re.escape(acknowledgment), lower_body, re.MULTILINE):
            errors.append(f"Required contributor acknowledgment is unchecked: {acknowledgment}")

    urls = VIDEO_LINE.findall(body)
    if exempt and not urls:
        if VIDEO_FIELD.search(body):
            errors.append("A supplied video must use a machine-readable HTTPS URL.")
        return errors
    if len(urls) != 1:
        errors.append("Provide exactly one machine-readable `Video URL: https://...` line.")
    elif error := validate_video_url(urls[0].rstrip("`>")):
        errors.append(error)
    return errors


def main() -> int:
    title = os.environ.get("PR_TITLE", "")
    body = os.environ.get("PR_BODY", "")
    errors = validate(
        title,
        body,
        author_login=os.environ.get("PR_AUTHOR", ""),
        author_association=os.environ.get("PR_AUTHOR_ASSOCIATION", ""),
        permission=os.environ.get("PR_AUTHOR_PERMISSION", ""),
        role_name=os.environ.get("PR_AUTHOR_ROLE_NAME", ""),
    )
    if errors:
        print("Pull request description needs attention:", file=sys.stderr)
        for error in errors:
            print(f"- {error}", file=sys.stderr)
        return 1
    if video_exempt(
        os.environ.get("PR_AUTHOR", ""),
        os.environ.get("PR_AUTHOR_ASSOCIATION", ""),
        os.environ.get("PR_AUTHOR_PERMISSION", ""),
        os.environ.get("PR_AUTHOR_ROLE_NAME", ""),
    ):
        print("Pull request description is valid; trusted repository permission exempts its author from the video requirement.")
    else:
        print("Pull request description structure and video URL format are valid.")
        print("Maintainers must still verify the video is accessible, genuine, relevant, and shows this revision.")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
