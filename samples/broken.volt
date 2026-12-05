{% extends "layouts/base.volt" %}

{% block content %}
    {% if user %}
        <p>{{ user.name|upper }}</p>
    {% endfor %}

    {% endif %}

    {{ total + 1
