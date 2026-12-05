{% extends "layouts/base.volt" %}

{# 一个使用常见 Volt 语法的示例页面 #}
{% block content %}
    <h1>{{ title|upper }}</h1>

    {% set visible_items = items|length %}
    {% if visible_items > 0 %}
        <ul class="cards">
            {% for key, item in items %}
                <li class="card {{ loop.index is even ? 'even' : 'odd' }}">
                    {% include "partials/card.volt" with ['item': item, 'key': key] %}
                </li>
            {% endfor %}
        </ul>
    {% else %}
        <p>暂无内容</p>
    {% endif %}

    <script>
        const cards = document.querySelectorAll('.card');
        cards.forEach((card) => {
            card.addEventListener('click', () => card.classList.toggle('selected'));
        });
    </script>

    <style>
        .cards { display: grid; gap: 1rem; }
        .card.selected { outline: 2px solid #38bdf8; }
    </style>

    {% cache "sidebar" %}
        {% include "partials/sidebar.volt" %}
    {% endcache %}

    {% switch status %}
        {% case "draft" %}
            <span>草稿</span>
        {% case "published" %}
            <span>已发布</span>
        {% default %}
            <span>未知</span>
    {% endswitch %}

    {% verbatim %}
        {{ 这里的内容不会被解析 }}
        {% if 也不会被解析 %}
    {% endverbatim %}
{% endblock %}

{% macro badge(text, kind = "info") %}
    <span class="badge badge-{{ kind }}">{{ text }}</span>
{% endmacro %}
