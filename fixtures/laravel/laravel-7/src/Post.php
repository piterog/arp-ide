<?php

namespace Arp\Fixture;

use Illuminate\Database\Eloquent\Model;

final class Post extends Model
{
    public function scopePublished($query)
    {
        return $query->where('published', true);
    }
}
